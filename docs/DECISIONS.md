# DECISIONS

> Append-only shared decision log. Every work-order session reads this file first and appends a dated entry before finishing.

## Protocol

1. Read this file in full at the start of every work-order session. It is short by design.
2. Append a dated entry at the end before finishing your session. Entry format below.
3. Contract docs under docs/contracts/ are normative. If you must deviate, update the contract doc AND record the deviation here, naming the affected work orders.
4. Never rewrite or reorder existing entries. Correct by appending.

## Entry format

```
## YYYY-MM-DD — WO<n>: <title>
- Decisions: <what you decided>
- Deviations: <from contracts, or "none">
- Learnings: <what later sessions should know>
- Impact on later WOs: <who is affected and how, or "none">
```

## Seeded 2026-12-24 (design conversation)

Decisions D1-D12 were made in the 2026-12-24 architecture conversation between Kev and the architect. They are the fixed points every work order builds on.

| # | Decision | Notes |
|---|----------|-------|
| D1 | The web app is a cockpit, not the engine. | Display and writing surface only; all state and decisions live in the Rust engine. |
| D2 | The Rust engine is the heart, with a hard scope limit. | Orchestration only: sqlite store, state machine, queue, dispatch, API. No port of the Python tools to Rust. |
| D3 | Storage is a single sqlite file, event-sourced, engine is the sole writer. | Append-only events table, projected leads table, jobs table. Default ./var/jobhunter.db, env JH_DB_PATH. |
| D4 | The inversion: the engine dispatches; agents claim NeedsAgent work through the API; humans write and approve. | Leads advance only via transitions. Agents on the loop, not in the loop. |
| D5 | Lead kinds are a tagged union; the dashboard view is a pure function of (kind, station). | FormFill, EmailDraft, CoverLetter, XOutreach, Manual. No view can drift from the state machine. |
| D6 | The human lane has WIP limit 1; the machine lane runs ahead and pre-stages the next lead. | One "now" lead at a time; preparation overlaps the human's current lead. |
| D7 | Leads carry priority and follow_up_due; stalled leads resurface via aging ticklers. | Follow-ups are a first-class state, not a memory. |
| D8 | Profile boundary: private profile dir (default ~/Documents/jobhunt/profile, env JH_PROFILE_DIR); repo ships profile.example/ only; no PII in the repo ever. | Open-source readiness without packaging work. |
| D9 | Three-runtime boundary invariants: the engine never does browser work or writes prose; tools never decide anything; the app never stores state. | Anyone can open any piece and know what it is. |
| D10 | Preserve from the old tools: guarded submit (never prose on lane 'auto'), dead-posting detection, confirmation scraping. | These were hard-won; they are requirements, not suggestions. |
| D11 | The editor lints outbound prose: no em dashes, no colons, no semicolons; lint errors name the fix. | Encoded as a lint, not as documentation. |
| D12 | Open-source onboarding and packaging are deferred. | Structure for it (D8), build it only after the hunt pays off. |

Newest entries go below this line, newest last.

## 2026-12-24 — Minimization pass (boss directive, no WO number)
- Decisions: The original WO2–WO9 were over-specified — they invented features (station chains, command enums, claims API, editor lint details, e2e suites) the boss never asked for. They are deleted and replaced with a foundation-only set: WO2 engine core (leads, minimal pipeline, WIP-1, tiny API), WO3 app shell (current lead on screen, next getting ready, stage placeholder), WO4 scan intake (scan output lands in the engine, auto leads flow through), WO5 placeholder marking where per-session feature work begins. The clarified flow, fixed by the boss: the daily scan keeps running; leads come through the pipeline one at a time and land in the cockpit one at a time; while one lead is worked the next gets ready; auto leads (no writing needed) go straight through already filled and just bing past. Foundation work orders carry no feature decisions; each feature gets decided in its own session with the boss.
- Deviations: WO1's contract docs (lead-model, api, event-envelope, tool-cli) are demoted from normative to provisional scaffolding — later WOs and feature sessions should simplify them freely and log changes here. The design doc's status line now says the same.
- Learnings: Do not fill unspecified design space with sensible defaults. An unanswered question in a work order is a question for the boss, not a decision for the agent. WO1 remains done; its code stands.
- Impact on later WOs: WO2 must not implement api.md's full surface — only the six endpoints in its own doc, trimming the contract where it conflicts and logging the trim here. WO3 consumes WO2's API, nothing more. WO4 couples to the scan's real output format and documents the coupling here.

## 2026-12-24 — WO1: Contracts and skeleton
- Decisions: Port 8787 confirmed (nothing else binds it). /snapshot shape recorded as flat (`queue.FormFill.Prefill`) with the flat-vs-nested question left to WO5; flat is the default if WO5 does not change it. No generic Note command: notes ride on transitions as `Transitioned` payload fields. Engine moves a lead from a machine station after a `ToolSucceeded` event, and human stations admit exactly one lead per kind (WIP-1 enforced at transition time, rejection code `WipLimit`). Added `Aged`, `PrioritySet`, and `CommandRejected` event types to the registry so ticklers, priority edits, and rejections stay legible in the event log.
- Deviations: None.
- Learnings: The design doc's station chains are unchanged; the contract docs only add the transition tables the design left implicit. XOutreach encodes the automation-forbidden rule by having no tool actor in its table at all.
- Impact on later WOs: WO2 implements the transition table and the fold-the-events projection test. WO3 consumes the job spec/result and exit-code contract plus the retry semantics for exit 1. WO5 finalizes the /snapshot shape and the provisional claims endpoints. WO6 mirrors GET /snapshot and WS /events. WO8 binds editor lint rules to the app. WO4 ports tools against the CLI contract and the purity rules.

## 2026-12-25 — WO2: Engine core
- Decisions: State set kept exactly as WO2 specifies: `New → Preparing → Ready → Now → Done | Skipped`. History is recorded as an append-only `events` table (seq, lead_id, from_state, to_state, actor, at, note) — WO2 allowed "events or an audit column"; events chosen because it keeps the history inspectable and matches D3's direction. Every transition writes one event row and updates the projected `leads` row in the same transaction. Intake synchronously advances `New → Preparing → Ready` in one transaction (Preparing is a no-op marker; what preparation means is WO4's job), so `New`/`Preparing` are never observable via the API. The six endpoints only; `take` requires `Ready` and rejects with `WipLimit` while any lead is in `Now`; `done` requires `Now`; `skip` accepts `Ready | Now`. `GET /next` returns the oldest `Ready` lead by `created_at`. Config from env only: `JH_DB_PATH` (default `./var/jobhunter.db`, parent dir auto-created) and `JH_PORT` (default 8787), bound to 127.0.0.1. New deps: rusqlite (bundled sqlite), axum+tokio, serde/serde_json, uuid, chrono. Verify: `cargo test` 10/10 pass (transition rules, WIP-1 rejection, intake→now→done flow, history path); `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --check` clean; `scripts/smoke.sh` curl transcript pasted below.
- Deviations (all trims of the demoted WO1 contracts, per the minimization directive): lead-model.md's five kinds, station chains, per-kind transition tables, WIP-per-kind, and priority/follow_up_due are NOT implemented — `kind` is a free string column defaulting to `Unclassified`, states are the six above, WIP-1 is global (one `Now` lead total, not per kind). api.md's X-Actor header, `/snapshot`, `/leads/:id`, `/leads/:id/commands`, WS `/events`, and claims are not implemented. Error codes kept: `lead_not_found`, `illegal_transition`, `WipLimit`, `validation_error`; response shape `{error:{code,message}}` kept. Actors recorded in events are `engine` (intake advance) and `human` (take/done/skip) — no tool/agent actors yet. Contract docs left untouched; the code + this entry supersede them for the WO2 surface.
- Learnings: Contract docs should be updated to match, but per the minimization entry they are provisional scaffolding and the boss reads DECISIONS first — logged here instead of editing four contract files that feature sessions will rewrite anyway. axum 0.8 route paths use `{id}` braces; `tokio::net::TcpListener` required (std listener does not implement axum's `Listener`). Skip body is optional JSON (`Option<Json<SkipBody>>`) so bare POSTs work.
- Impact on later WOs: WO3 (app shell) consumes exactly these six endpoints on 127.0.0.1:8787; lead JSON shape is `{id, url, kind, state, payload_json, created_at, updated_at}` and `/now`+`/next` return `{lead: <lead|null>}`. WO4 (scan intake) owns classification of `kind` and the auto-lead path; it will likely add the auto-advance logic at intake (currently hard-wired to Ready) and owns deciding what "Preparing" does. WO5+ feature sessions own re-introducing per-kind behavior, priority, and the richer API surface.

Smoke transcript (scripts/smoke.sh, temp db, 2026-12-25):
```
## POST /leads (intake two leads)
{"id":"518832e2-...","url":"https://acme.example/jobs/senior-eng","kind":"FormFill","state":"Ready","payload_json":{"title":"Senior Engineer"},...}  -> HTTP 201
{"id":"a8e71f9b-...","url":"https://globex.example/careers/apply","kind":"CoverLetter","state":"Ready","payload_json":null,...}  -> HTTP 201
## GET /next (oldest ready lead)
{"lead":{"id":"518832e2-...","state":"Ready",...}}  -> HTTP 200
## POST /leads/518832e2.../take
{"id":"518832e2-...","state":"Now",...}  -> HTTP 200
## GET /now
{"lead":{"id":"518832e2-...","state":"Now",...}}  -> HTTP 200
## WIP-1: take second lead while one is in Now
{"error":{"code":"WipLimit","message":"a lead is already in Now; finish or skip it first"}}  -> HTTP 409
## POST /leads/518832e2.../done
{"id":"518832e2-...","state":"Done",...}  -> HTTP 200
## POST /leads/a8e71f9b.../skip {"reason":"not a fit"}
{"id":"a8e71f9b-...","state":"Skipped",...}  -> HTTP 200
## GET /now and /next after
{"lead":null}  -> HTTP 200
{"lead":null}  -> HTTP 200
## Event history of lead 1
  seq=1 None -> New by engine
  seq=2 New -> Preparing by engine
  seq=3 Preparing -> Ready by engine
  seq=7 Ready -> Now by human
  seq=8 Now -> Done by human
```
(seq 4-6 are lead 2's intake events; events are global AUTOINCREMENT across leads.)
