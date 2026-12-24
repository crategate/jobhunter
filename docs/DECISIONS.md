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

## 2026-12-24 — WO1: Contracts and skeleton
- Decisions: Port 8787 confirmed (nothing else binds it). /snapshot shape recorded as flat (`queue.FormFill.Prefill`) with the flat-vs-nested question left to WO5; flat is the default if WO5 does not change it. No generic Note command: notes ride on transitions as `Transitioned` payload fields. Engine moves a lead from a machine station after a `ToolSucceeded` event, and human stations admit exactly one lead per kind (WIP-1 enforced at transition time, rejection code `WipLimit`). Added `Aged`, `PrioritySet`, and `CommandRejected` event types to the registry so ticklers, priority edits, and rejections stay legible in the event log.
- Deviations: None.
- Learnings: The design doc's station chains are unchanged; the contract docs only add the transition tables the design left implicit. XOutreach encodes the automation-forbidden rule by having no tool actor in its table at all.
- Impact on later WOs: WO2 implements the transition table and the fold-the-events projection test. WO3 consumes the job spec/result and exit-code contract plus the retry semantics for exit 1. WO5 finalizes the /snapshot shape and the provisional claims endpoints. WO6 mirrors GET /snapshot and WS /events. WO8 binds editor lint rules to the app. WO4 ports tools against the CLI contract and the purity rules.
