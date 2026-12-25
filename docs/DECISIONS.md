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

## 2026-12-25 — WO3: App shell
- Decisions: App consumes WO2's six endpoints via a Zustand store (`app/src/store.ts`) that polls GET /now + GET /next every 2s and mirrors them plus a connection status (D9: no app-owned state). Done/Skip buttons POST to the engine and then force a refresh; the poller skips a tick while a POST is in flight so a slow action can't race the GETs. Engine base URL defaults to http://127.0.0.1:8787, overridable with VITE_ENGINE_URL. Layout: left = current lead (kind, url, first 4 payload fields), right 45% = dashed "Brave window — reserved" placeholder, bottom strip = up-next lead. Plain dark CSS, no component library. Polling interval is a constant (POLL_MS) in store.ts; feature sessions that add WS /events should replace the interval, not stack on it.
- Deviations: Engine change WO2 didn't call for: added `tower-http` CorsLayer::permissive() to api.rs — the browser app (vite port) is a different origin than the loopback API and every fetch was CORS-blocked before this. Justified because the engine binds 127.0.0.1 only, so permissive CORS exposes nothing beyond local pages; logged here per contract-deviation protocol. cargo clippy -D warnings clean, 10/10 tests pass, fmt clean after the change.
- Learnings: `google-chrome --headless --dump-dom --timeout` dumps at load event, before fetches resolve — it falsely showed "engine down". Real verification needs CDP (python websocket-client against --remote-debugging-port, Runtime.evaluate to click buttons). vite preview binds ::1 by default; use `--host 127.0.0.1` or the page origin won't match the engine for CORS. vite preview serves from disk, so rebuilds don't need a restart.
- Impact on later WOs: WO4 (scan intake) needs no app changes — new leads appear in the Up-next strip automatically. The first feature session should know: (1) the store is the single place that talks to the engine — add endpoints there; (2) lastError in the store surfaces action failures in the statusbar; (3) the stage panel is an `<aside class="stage-panel">` — the Brave split-window arrangement replaces its geometry at the OS level, nothing in-app.

## 2026-12-25 — WO3 revision: push over poll (boss directive)
- Decisions: Replaced the 2s polling with engine push. The engine now has a seventh endpoint, WS `GET /events`, that broadcasts `{"type":"changed"}` (nothing else — data never travels the socket) after every mutation: intake, take, done, skip. Built on a tokio broadcast channel (capacity 64); each WS client gets a forwarding task that exits when its send fails. The app store subscribes via `startEvents()` (reconnect every 1s after a drop, `connection` follows the socket), and re-pulls /now + /next on every notice — so the app still mirrors the API only (D9), just without asking. New engine deps: futures-util, axum ws feature. Rationale per the boss: push invalidation is foundation, not a feature; WO3's "no WS yet" was wrong about what the foundation needs.
- Deviations: WO2's "six endpoints only" trim is extended to seven; logged here rather than editing WO2's entry. `/events` payload is a bare change notice, NOT WO1's provisional event-envelope contract — feature sessions that need real event envelopes (lead id, transition, actor) will extend it.
- Learnings: WS verification needs real time, not virtual-time — the CDP harness (python websocket-client, Runtime.evaluate to click, engine-side curl to cause changes) exercises the whole push path. Reconnect works: killing the engine flips the statusbar to "engine down" within ~2s and it recovers on restart. Also learned from this session: chrome `--dump-dom --timeout` snapshots at load, useless for fetch-driven pages.
- Impact on later WOs: WO4's auto-leads will now appear in the cockpit the instant intake lands — no polling delay to account for. WO5+ feature sessions consuming events get a `changed`-only socket; if they need richer envelopes they extend the broadcast payload. The WO3 entry above is superseded wherever it mentions the poll interval.

## 2026-12-25 — Foundation pass 2: history endpoints + contract rewrite (boss directive)
- Decisions: (1) Added two read endpoints so history is observable over HTTP, not just through sqlite: `GET /leads` (all leads oldest-first; `?state=Done,Skipped` comma-filter; unknown state → 400 `validation_error`) and `GET /leads/{id}/events` (the lead's full event log; unknown id → 404 `lead_not_found`). The engine surface is now nine endpoints. (2) Rewrote all four contract docs (`api.md`, `lead-model.md`, `event-envelope.md`, `tool-cli.md`) to describe the code as it exists — nine endpoints, six flat states, free-string kind, global WIP-1, the actual event row shape, tool-cli marked standing-where-real and aspirational-where-deferred. Each doc keeps a header pointing at the design doc for the original full model so feature sessions can reintroduce pieces without resurrecting guesswork. (3) WO4's constraint "no new API endpoints" amended in its own file: the history endpoints it needs now exist, so its verify step's "auto leads show as Done in history" runs against `GET /leads?state=Done`.
- Deviations: None — these docs were declared provisional scaffolding and are now simply accurate scaffolding. The api.md "no actor header" and tool-cli "dispatch deferred" notes record absences, not deviations.
- Learnings: `cargo test` passing does NOT guarantee a fresh `jh-engine` dev binary — after code changes always `cargo build` before launching the binary or you smoke-test a stale one (cost one confusing 405 round this session). `GET /leads` and the events route are `get(list).post(intake)` style chains on one path — axum 0.8 `.route()` merges methods fine.
- Impact on later WOs: WO4 consumes `GET /leads?state=Done` for its verify and gets `payload_json` as the agreed place to stash the auto/human classification until a feature promotes it. Feature sessions must treat the rewritten contracts as normative again — they match the code — and log any deviation per protocol. WO5's placeholder stands unchanged. Per the boss: extending `scripts/smoke.sh` to the nine-endpoint surface (incl. WS /events) is now a WO4 deliverable, not a loose cleanup item.

## 2026-12-25 — WO4: Scan intake
- Decisions: (1) Coupling, boss-approved: the scan's daily report `~/Documents/jobhunt/leads/<YYYY-MM-DD>.md` — NOT the `out/prescreen/<date>.json` machine pools (271 form + 300 probe + 108 wellfound/day would flood the WIP-1 pipeline). Intake parses two markdown tables: "Top form and auto leads" (`| Company | Role | Location | Lane hint | Link |`; lane hint `auto` → classification `auto`, `form-fill` → `human`) and "Email leads" (`| Company | Role | Recipient | Posting |`). Boss decision: email leads are **human lane** (kind `EmailDraft`, classification `human`) even though WS2 drafts them. Form/auto rows are kind `FormFill`; classification lives in `payload_json` per the foundation-pass-2 agreement, alongside company/role/location/lane/source_date. (2) Ingestion path: `scripts/intake-scan.py` (stdlib only; `--date`, `--engine`, `--leads-dir`/`JH_LEADS_DIR`, `--dry-run`), reading the newest `<date>.md` by default. Idempotency is script-side: it fetches `GET /leads`, matches on url, skips existing. (3) Auto-advance is engine-side: `POST /leads` with `payload.classification == "auto"` records `Ready → Done` (actor `engine`, note "auto lead: no writing needed") in the same transaction — auto leads land directly in history and never occupy `Now`. api.md §3.1 updated to say so. (4) `scripts/smoke.sh` now covers the full nine-endpoint surface: added `GET /leads`, `GET /leads?state=Done,Skipped`, `GET /leads/{id}/events` over HTTP, and a WS `/events` check (python websocket-client subscribes, a threaded intake mutation causes the broadcast, assert `{"type":"changed"}`).
- Deviations: None against contracts. Boss decisions logged: md-report coupling over JSON pools; email leads = human lane. Idempotency lives in the script rather than a url-unique constraint in the engine — a second POST of the same url from any other client would still duplicate; acceptable because intake-scan.py is the only writer path.
- Learnings: `cargo test` passing does NOT rebuild the `jh-engine` dev binary — the exact failure the foundation entry warned about burned this session too (smoke ran green against a stale binary where auto leads stayed `Ready`; a `cargo build` fixed it). When the scan's header says "N email leads" that is the JSON pool count; the md table may list fewer (25 pool vs 20 table rows on 2026-12-23). Pre-existing doc bug noticed, not fixed: api.md §3.1 claims unknown fields are rejected, but `IntakeBody` has no `deny_unknown_fields` — contract overstates the code. Pre-existing leads in the scan repo (tracker.csv, older md files) are NOT intaken — only the daily report's two tables, by design.
- Impact on later WOs: The first feature session must know: (1) what is stubbed — auto leads arrive `Done` with NO filling work done; "already filled from their time in the pipeline" is currently fiction (Preparing is still a no-op marker). The real filling (tool dispatch, D10 guarded submit, confirmation scraping) is feature work. (2) Human leads wait in `Ready` with writing still entirely undone — staging form fills / email drafts against them is the natural next feature. (3) `payload_json.classification` is the promoted-when-ready field; per-kind station chains can key off `kind` + `lane`. (4) The scan side can evolve safely only if it keeps the two table shapes or updates `scripts/intake-scan.py` + this entry together. WO5+ sessions: to load a live day's leads into the running engine, just run `python3 scripts/intake-scan.py` while the engine is up.

Verify transcript (scripts/smoke.sh + real intake, temp db, 2026-12-25):
```
## cargo test: 13 passed (added auto_lead_flows_through_to_done_at_intake,
##   human_classification_does_not_auto_advance)
## cargo clippy --all-targets -- -D warnings: clean; cargo fmt --check: clean
## scripts/smoke.sh: nine-endpoint surface, exit 0 —
##   POST /leads x2 -> 201, GET /next -> 200, take -> 200, GET /now -> 200,
##   WIP-1 second take -> 409 WipLimit, done -> 200, skip -> 200,
##   GET /now + /next -> null/null, sqlite history path,
##   GET /leads -> 200, GET /leads?state=Done,Skipped -> 200,
##   GET /leads/{id}/events -> 200,
##   WS /events: received {'type': 'changed'} after threaded intake mutation -> OK

## Real intake against ~/Documents/jobhunt/leads/2026-12-23.md (engine on temp db):
$ python3 scripts/intake-scan.py --engine http://127.0.0.1:8792
report: /home/kev/Documents/jobhunt/leads/2026-12-23.md
parsed: 39 form/auto rows, 20 email rows -> 59 leads
  + nahc.io [auto] -> Done (c8b38272...)     # all 14 auto rows -> Done
  + Gauntlet [human] -> Ready (e206bb10...)  # 20 form-fill + 20 email -> Ready
done: 59 created, 0 already existed (url match)
$ python3 scripts/intake-scan.py   # re-run
done: 0 created, 59 already existed (url match)   # idempotent
## GET /next -> Gauntlet | FormFill | Ready   (auto leads never occupy the pipe)
## GET /leads?state=Done -> 14 Done (nahc.io - Senior Full-Stack Engineer (Go) ...)
## auto lead event path:
  None -> New by engine
  New -> Preparing by engine
  Preparing -> Ready by engine
  Ready -> Done by engine - auto lead: no writing needed
```

## 2026-12-24 — Audit pass (no WO number, read-only)
- Decisions: None — audit only, at the boss's request for a foundational state check before feature work. Re-verified the working tree: 13/13 engine tests, clippy -D warnings clean, fmt clean, tsc -b clean, app dist builds, dev binary confirmed fresh by live curl (`GET /leads` -> 200, WS `/events` -> 101 upgrade).
- Deviations: none.
- Learnings: HEAD is one commit behind reality — the entire WO2-revision/WO3/WO4/foundation-pass-2 body (contracts rewrite, WS /events, history endpoints, app shell, scan intake) exists only as uncommitted working-tree changes. The working tree is the source of truth; commit it before building features on top. There is no launcher script (scripts/ has only smoke.sh + intake-scan.py) and no var/ dir yet — the sqlite file is auto-created on first boot at JH_DB_PATH (default ./var/jobhunter.db) and persists across boots because it is a plain file, engine sole writer.
- Impact on later WOs: The next session should start by committing the working tree, then write the launcher script (boss-requested). The lead-gutter feature needs no engine work — `GET /leads?state=Ready` (oldest-first) already gives exactly the requested bottom-to-top queue semantics; only app-side store + component work, plus OS-level Brave window placement.
