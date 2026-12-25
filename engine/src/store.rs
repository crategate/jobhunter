use chrono::Utc;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{EngineError, Result};

/// Minimal pipeline states (WO2). Kind-specific station chains from the WO1
/// lead-model contract are deferred to feature sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum State {
    New,
    Preparing,
    Ready,
    Now,
    Done,
    Skipped,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::New => "New",
            State::Preparing => "Preparing",
            State::Ready => "Ready",
            State::Now => "Now",
            State::Done => "Done",
            State::Skipped => "Skipped",
        }
    }
}

impl std::str::FromStr for State {
    type Err = EngineError;

    fn from_str(s: &str) -> Result<Self> {
        match s {
            "New" => Ok(State::New),
            "Preparing" => Ok(State::Preparing),
            "Ready" => Ok(State::Ready),
            "Now" => Ok(State::Now),
            "Done" => Ok(State::Done),
            "Skipped" => Ok(State::Skipped),
            other => Err(EngineError::Validation(format!("unknown state {other}"))),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Lead {
    pub id: String,
    pub url: String,
    pub kind: String,
    pub state: State,
    #[serde(rename = "payload_json")]
    pub payload: serde_json::Value,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Event {
    pub seq: i64,
    pub lead_id: String,
    pub from_state: Option<State>,
    pub to_state: State,
    pub actor: String,
    pub at: String,
    pub note: Option<String>,
}

/// The engine is the sole writer of the sqlite file (D3). A single connection
/// guarded by a mutex is enough for a localhost single-writer store.
pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &str) -> Result<Store> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS leads (
                 id         TEXT PRIMARY KEY,
                 url        TEXT NOT NULL,
                 kind       TEXT NOT NULL,
                 state      TEXT NOT NULL,
                 payload    TEXT NOT NULL,
                 created_at TEXT NOT NULL,
                 updated_at TEXT NOT NULL
             );
             CREATE TABLE IF NOT EXISTS events (
                 seq        INTEGER PRIMARY KEY AUTOINCREMENT,
                 lead_id    TEXT NOT NULL REFERENCES leads(id),
                 from_state TEXT,
                 to_state   TEXT NOT NULL,
                 actor      TEXT NOT NULL,
                 at         TEXT NOT NULL,
                 note       TEXT
             );",
        )?;
        Ok(Store { conn })
    }

    /// Intake a lead. The engine immediately advances it New → Preparing →
    /// Ready; "preparing" is currently a no-op (WO2). If the intake payload
    /// carries `classification: "auto"` (WO4: the scan says this lead needs
    /// nothing written), the lead also advances straight through Ready → Done
    /// in the same transaction — it was already filled during its time in
    /// Preparing, so it only ever appears in history, never in Now.
    pub fn intake(&mut self, url: &str, kind: &str, payload: serde_json::Value) -> Result<Lead> {
        if url.is_empty() {
            return Err(EngineError::Validation("url".into()));
        }
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let payload_str = serde_json::to_string(&payload)
            .map_err(|_| EngineError::Validation("payload".into()))?;

        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO leads (id, url, kind, state, payload, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            params![id, url, kind, State::New.as_str(), payload_str, now],
        )?;
        Self::record_event(&tx, &id, None, State::New, "engine", None)?;
        Self::record_event(&tx, &id, Some(State::New), State::Preparing, "engine", None)?;
        Self::record_event(
            &tx,
            &id,
            Some(State::Preparing),
            State::Ready,
            "engine",
            None,
        )?;
        if payload.get("classification").and_then(|c| c.as_str()) == Some("auto") {
            Self::record_event(
                &tx,
                &id,
                Some(State::Ready),
                State::Done,
                "engine",
                Some("auto lead: no writing needed"),
            )?;
        }
        tx.commit()?;

        self.get(&id)
    }

    /// Record one transition in the events table and advance the lead's state.
    fn record_event(
        conn: &Connection,
        lead_id: &str,
        from: Option<State>,
        to: State,
        actor: &str,
        note: Option<&str>,
    ) -> Result<i64> {
        let at = Utc::now().to_rfc3339();
        let from_str = from.map(|s| s.as_str());
        conn.execute(
            "UPDATE leads SET state = ?2, updated_at = ?3 WHERE id = ?1",
            params![lead_id, to.as_str(), at],
        )?;
        conn.execute(
            "INSERT INTO events (lead_id, from_state, to_state, actor, at, note)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![lead_id, from_str, to.as_str(), actor, at, note],
        )?;
        Ok(conn.last_insert_rowid())
    }

    fn row_to_lead(row: &rusqlite::Row<'_>) -> rusqlite::Result<Lead> {
        let state: String = row.get(3)?;
        let payload: String = row.get(4)?;
        Ok(Lead {
            id: row.get(0)?,
            url: row.get(1)?,
            kind: row.get(2)?,
            state: state.parse().map_err(|_| rusqlite::Error::InvalidQuery)?,
            payload: serde_json::from_str(&payload).map_err(|_| rusqlite::Error::InvalidQuery)?,
            created_at: row.get(5)?,
            updated_at: row.get(6)?,
        })
    }

    const LEAD_COLUMNS: &'static str = "id, url, kind, state, payload, created_at, updated_at";

    pub fn get(&self, id: &str) -> Result<Lead> {
        let sql = format!("SELECT {} FROM leads WHERE id = ?1", Self::LEAD_COLUMNS);
        self.conn
            .query_row(&sql, params![id], Self::row_to_lead)
            .map_err(|_| EngineError::NotFound)
    }

    /// The lead in `Now`, or null. At most one exists (WIP-1).
    pub fn now(&self) -> Result<Option<Lead>> {
        let sql = format!(
            "SELECT {} FROM leads WHERE state = 'Now' ORDER BY updated_at DESC LIMIT 1",
            Self::LEAD_COLUMNS
        );
        match self.conn.query_row(&sql, [], Self::row_to_lead) {
            Ok(lead) => Ok(Some(lead)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// The next lead to get ready: oldest `Ready` lead. One-at-a-time pipeline
    /// (WO2) — priority/follow_up_due sorting from the WO1 contract is
    /// deferred until a feature needs it.
    pub fn next(&self) -> Result<Option<Lead>> {
        let sql = format!(
            "SELECT {} FROM leads WHERE state = 'Ready' ORDER BY created_at ASC LIMIT 1",
            Self::LEAD_COLUMNS
        );
        match self.conn.query_row(&sql, [], Self::row_to_lead) {
            Ok(lead) => Ok(Some(lead)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// All leads, optionally filtered by states, oldest first. Powers
    /// `GET /leads` — the history view WO4's verify step needs.
    pub fn list(&self, states: &[State]) -> Result<Vec<Lead>> {
        let sql = if states.is_empty() {
            format!(
                "SELECT {} FROM leads ORDER BY created_at ASC",
                Self::LEAD_COLUMNS
            )
        } else {
            // States come from the closed State enum, so interpolating their
            // quoted names is safe from injection.
            let names: Vec<String> = states.iter().map(|s| format!("'{}'", s.as_str())).collect();
            format!(
                "SELECT {} FROM leads WHERE state IN ({}) ORDER BY created_at ASC",
                Self::LEAD_COLUMNS,
                names.join(", ")
            )
        };
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], Self::row_to_lead)?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    /// Ready → Now. Rejected while another lead is in `Now` (WIP-1).
    pub fn take(&mut self, id: &str) -> Result<Lead> {
        self.conn.execute("BEGIN IMMEDIATE", [])?;
        let result = (|| {
            let lead = self.get(id)?;
            if lead.state != State::Ready {
                return Err(EngineError::IllegalTransition {
                    from: lead.state.as_str().into(),
                    to: State::Now.as_str().into(),
                });
            }
            if self.now()?.is_some() {
                return Err(EngineError::WipLimit);
            }
            Self::record_event(
                &self.conn,
                id,
                Some(State::Ready),
                State::Now,
                "human",
                None,
            )?;
            self.get(id)
        })();
        self.conn.execute("COMMIT", [])?;
        result
    }

    /// Now → Done. Only the current lead can be finished.
    pub fn done(&mut self, id: &str) -> Result<Lead> {
        self.transition_from(id, &[State::Now], State::Done, None)
    }

    /// Ready | Now → Skipped.
    pub fn skip(&mut self, id: &str, reason: Option<&str>) -> Result<Lead> {
        self.transition_from(id, &[State::Ready, State::Now], State::Skipped, reason)
    }

    fn transition_from(
        &mut self,
        id: &str,
        legal_from: &[State],
        to: State,
        note: Option<&str>,
    ) -> Result<Lead> {
        let lead = self.get(id)?;
        if !legal_from.contains(&lead.state) {
            return Err(EngineError::IllegalTransition {
                from: lead.state.as_str().into(),
                to: to.as_str().into(),
            });
        }
        Self::record_event(&self.conn, id, Some(lead.state), to, "human", note)?;
        self.get(id)
    }

    /// Full event history of one lead, seq ascending.
    pub fn events(&self, id: &str) -> Result<Vec<Event>> {
        self.get(id)?; // 404 on unknown lead
        let mut stmt = self.conn.prepare(
            "SELECT seq, lead_id, from_state, to_state, actor, at, note
             FROM events WHERE lead_id = ?1 ORDER BY seq ASC",
        )?;
        let rows = stmt.query_map(params![id], |row| {
            let from: Option<String> = row.get(2)?;
            let to: String = row.get(3)?;
            Ok(Event {
                seq: row.get(0)?,
                lead_id: row.get(1)?,
                from_state: from.map(|s| s.parse().unwrap()),
                to_state: to.parse().unwrap(),
                actor: row.get(4)?,
                at: row.get(5)?,
                note: row.get(6)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }
}

impl From<rusqlite::Error> for EngineError {
    fn from(e: rusqlite::Error) -> Self {
        EngineError::Internal(e.to_string())
    }
}

impl From<std::io::Error> for EngineError {
    fn from(e: std::io::Error) -> Self {
        EngineError::Internal(e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Store {
        Store::open(":memory:").unwrap()
    }

    #[test]
    fn intake_advances_to_ready_with_history() {
        let mut s = store();
        let lead = s
            .intake(
                "https://x.example/jobs/1",
                "FormFill",
                serde_json::json!({}),
            )
            .unwrap();
        assert_eq!(lead.state, State::Ready);

        let events = s.events(&lead.id).unwrap();
        let path: Vec<&str> = events.iter().map(|e| e.to_state.as_str()).collect();
        assert_eq!(path, vec!["New", "Preparing", "Ready"]);
        assert!(events.iter().all(|e| e.actor == "engine"));
        assert!(events[0].from_state.is_none());
        assert_eq!(events[1].from_state, Some(State::New));
    }

    #[test]
    fn take_moves_ready_to_now() {
        let mut s = store();
        let lead = s
            .intake("https://x.example/jobs/1", "Manual", serde_json::json!({}))
            .unwrap();
        let taken = s.take(&lead.id).unwrap();
        assert_eq!(taken.state, State::Now);
        assert_eq!(s.now().unwrap().unwrap().id, lead.id);
    }

    #[test]
    fn take_rejects_when_a_lead_is_in_now() {
        let mut s = store();
        let a = s
            .intake("https://x.example/a", "Manual", serde_json::json!({}))
            .unwrap();
        let b = s
            .intake("https://x.example/b", "Manual", serde_json::json!({}))
            .unwrap();
        s.take(&a.id).unwrap();
        assert_eq!(s.take(&b.id).unwrap_err(), EngineError::WipLimit);
    }

    #[test]
    fn take_rejects_lead_not_ready() {
        let mut s = store();
        let a = s
            .intake("https://x.example/a", "Manual", serde_json::json!({}))
            .unwrap();
        s.take(&a.id).unwrap();
        assert_eq!(
            s.take(&a.id).unwrap_err(),
            EngineError::IllegalTransition {
                from: "Now".into(),
                to: "Now".into(),
            }
        );
    }

    #[test]
    fn done_only_from_now() {
        let mut s = store();
        let a = s
            .intake("https://x.example/a", "Manual", serde_json::json!({}))
            .unwrap();
        assert_eq!(
            s.done(&a.id).unwrap_err(),
            EngineError::IllegalTransition {
                from: "Ready".into(),
                to: "Done".into(),
            }
        );
        s.take(&a.id).unwrap();
        assert_eq!(s.done(&a.id).unwrap().state, State::Done);
        assert!(s.now().unwrap().is_none());
    }

    #[test]
    fn skip_frees_now_slot() {
        let mut s = store();
        let a = s
            .intake("https://x.example/a", "Manual", serde_json::json!({}))
            .unwrap();
        let b = s
            .intake("https://x.example/b", "Manual", serde_json::json!({}))
            .unwrap();
        s.take(&a.id).unwrap();
        assert_eq!(
            s.skip(&a.id, Some("not a fit")).unwrap().state,
            State::Skipped
        );
        assert!(s.now().unwrap().is_none());
        assert_eq!(s.take(&b.id).unwrap().state, State::Now);
    }

    #[test]
    fn next_is_oldest_ready() {
        let mut s = store();
        let a = s
            .intake("https://x.example/a", "Manual", serde_json::json!({}))
            .unwrap();
        let _b = s
            .intake("https://x.example/b", "Manual", serde_json::json!({}))
            .unwrap();
        assert_eq!(s.next().unwrap().unwrap().id, a.id);
        s.take(&a.id).unwrap();
        assert_eq!(s.next().unwrap().unwrap().url, "https://x.example/b");
    }

    #[test]
    fn list_filters_by_state_oldest_first() {
        let mut s = store();
        let a = s
            .intake("https://x.example/a", "Manual", serde_json::json!({}))
            .unwrap();
        let _b = s
            .intake("https://x.example/b", "Manual", serde_json::json!({}))
            .unwrap();
        s.take(&a.id).unwrap();
        s.done(&a.id).unwrap();

        assert_eq!(s.list(&[]).unwrap().len(), 2);
        let done = s.list(&[State::Done]).unwrap();
        assert_eq!(done.len(), 1);
        assert_eq!(done[0].id, a.id);
        assert_eq!(s.list(&[State::Ready, State::Done]).unwrap().len(), 2);
    }

    #[test]
    fn unknown_lead_is_404() {
        let mut s = store();
        assert_eq!(s.take("no-such-id").unwrap_err(), EngineError::NotFound);
    }

    #[test]
    fn intake_requires_url() {
        let mut s = store();
        assert_eq!(
            s.intake("", "Manual", serde_json::json!({})).unwrap_err(),
            EngineError::Validation("url".into())
        );
    }

    #[test]
    fn auto_lead_flows_through_to_done_at_intake() {
        let mut s = store();
        let lead = s
            .intake(
                "https://x.example/jobs/auto",
                "FormFill",
                serde_json::json!({"classification": "auto"}),
            )
            .unwrap();
        assert_eq!(lead.state, State::Done);

        // An auto lead never occupies the pipeline.
        assert!(s.next().unwrap().is_none());
        assert!(s.now().unwrap().is_none());
        let done = s.list(&[State::Done]).unwrap();
        assert_eq!(done.len(), 1);

        let events = s.events(&lead.id).unwrap();
        let path: Vec<&str> = events.iter().map(|e| e.to_state.as_str()).collect();
        assert_eq!(path, vec!["New", "Preparing", "Ready", "Done"]);
        assert_eq!(
            events[3].note.as_deref(),
            Some("auto lead: no writing needed")
        );
    }

    #[test]
    fn human_classification_does_not_auto_advance() {
        let mut s = store();
        let lead = s
            .intake(
                "https://x.example/jobs/human",
                "FormFill",
                serde_json::json!({"classification": "human"}),
            )
            .unwrap();
        assert_eq!(lead.state, State::Ready);
        assert!(s.list(&[State::Done]).unwrap().is_empty());
    }

    #[test]
    fn full_flow_intake_now_done() {
        let mut s = store();
        let lead = s
            .intake(
                "https://x.example/jobs/9",
                "FormFill",
                serde_json::json!({"title": "Eng"}),
            )
            .unwrap();
        assert_eq!(lead.payload, serde_json::json!({"title": "Eng"}));
        assert!(s.next().unwrap().is_some());

        s.take(&lead.id).unwrap();
        assert!(s.next().unwrap().is_none());
        assert!(s.now().unwrap().is_some());

        s.done(&lead.id).unwrap();
        assert!(s.now().unwrap().is_none());

        let events = s.events(&lead.id).unwrap();
        let path: Vec<&str> = events.iter().map(|e| e.to_state.as_str()).collect();
        assert_eq!(path, vec!["New", "Preparing", "Ready", "Now", "Done"]);
    }
}
