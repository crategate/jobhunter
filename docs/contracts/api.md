# API contract

Normative. Binds the engine, the app store, and any tool/agent that talks to the engine.

> Rewritten 2026-12-25 to match the implemented foundation (see DECISIONS
> entries for WO2 and the 2026-12-25 boss directives). The original full
> surface (`/snapshot`, per-kind stations, claims, `X-Actor`) lives in the
> design doc and may be reintroduced by feature sessions as they land.

The engine serves this API on `127.0.0.1:8787` (env `JH_PORT`), HTTP plus
WebSocket. Localhost only; no auth.

## 1. Conventions

1. All bodies are JSON. All timestamps are RFC 3339 with offset.
2. Error bodies are `{error: {code, message}}` only. `code` is stable snake_case; `message` is safe to show a human.
3. IDs are UUID strings.
4. Actors are recorded server-side (`engine` for intake advance, `human` for take/done/skip). There is no actor header yet.

## 2. Lead shape

```json
{
  "id": "dafbda2a-…",
  "url": "https://acme.example/jobs/senior-eng",
  "kind": "FormFill",
  "state": "Ready",
  "payload_json": {"title": "Senior Engineer"},
  "created_at": "2026-12-25T01:57:07.491215171+00:00",
  "updated_at": "2026-12-25T01:57:07.491366423+00:00"
}
```

- `kind` is a free string, default `Unclassified`. The closed kind registry from the original lead-model contract is deferred to feature sessions.
- `state` is one of `New | Preparing | Ready | Now | Done | Skipped`.
- `payload_json` is an arbitrary JSON object of lead facts; `null` when empty.

## 3. Endpoints

### 3.1 `POST /leads` — intake

Body: `{"url": "…" (required, non-empty), "kind": "…" (optional), "payload": {…} (optional)}`.

Creates the lead and synchronously advances `New → Preparing → Ready` in one
transaction, so `New`/`Preparing` are never observable. Returns the lead with
HTTP 201. Unknown fields are rejected (`validation_error`).

If `payload.classification` is the string `"auto"` (WO4: the scan says this
lead needs nothing written), the engine additionally advances `Ready → Done`
in the same transaction — the lead flows straight to history and never
occupies `Now`. Any other classification behaves as above. Classification is
supplied by the caller; the engine only acts on it.

### 3.2 `GET /now` → `{lead: <lead|null>}`

The lead in `Now`, or null. At most one lead is in `Now` at any time (WIP-1,
global — not per kind).

### 3.3 `GET /next` → `{lead: <lead|null>}`

The oldest `Ready` lead by `created_at`, or null. This is the one-at-a-time
pipeline: one lead gets ready while the human works the current one.
Priority/follow-up sorting is deferred to feature sessions.

### 3.4 `POST /leads/{id}/take`

`Ready → Now`. Rejects with HTTP 409 `WipLimit` while any lead is in `Now`.
Rejects with HTTP 409 `illegal_transition` from any other state.

### 3.5 `POST /leads/{id}/done`

`Now → Done`. `illegal_transition` from any other state.

### 3.6 `POST /leads/{id}/skip`

`Ready | Now → Skipped`. Body is optional JSON `{"reason": "…"}`; a bare POST
works. The reason is recorded in the event history.

### 3.7 `GET /leads` → `{leads: [<lead>…]}`

All leads, oldest first. `?state=Done,Skipped` filters to those states
(comma-separated). Unknown state names are rejected with `validation_error`.
This is the history view: terminal leads are only visible here.

### 3.8 `GET /leads/{id}/events` → `{lead_id, events: [<event>…]}`

One lead's full event history, seq ascending. See `event-envelope.md` for the
row shape. Unknown id: HTTP 404 `lead_not_found`.

### 3.9 `WS /events` — change notices

On connect: no replay, no snapshot. After every mutation (intake, take, done,
skip) the engine broadcasts one text frame:

```json
{"type": "changed"}
```

That is the entire wire format. Lead data never travels the socket; clients
re-pull `GET /now` + `GET /next` on each notice. A richer envelope (per-lead
events, replay from seq) is a feature-session decision.

## 4. Error codes

| Code | HTTP | Meaning |
|------|------|---------|
| `lead_not_found` | 404 | No lead with that id. |
| `illegal_transition` | 409 | Transition not legal from the lead's current state. |
| `WipLimit` | 409 | A lead is already in `Now`; finish or skip it first. |
| `validation_error` | 400 | Missing/invalid field (e.g. empty url, unknown state name). |
| `internal` | 500 | Anything else. |

## 5. CORS

Permissive (`Access-Control-Allow-Origin: *`) because the engine binds
loopback only. The browser app runs on a different localhost port (vite), so
browser fetches require this.
