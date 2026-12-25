# WO2: Engine Core — Leads In, One At A Time
Status: Not started | Decided: 2026-12-24 (revised)

## Mission

Leads exist in the engine, move through a minimal pipeline, and exactly one at a time lands in the cockpit. While one lead is with the human, the engine prepares the next. Nothing else — every other behavior is a later feature session.

## Read first

1. `docs/DECISIONS.md`
2. `docs/contracts/` — treat these as provisional scaffolding from WO1, not gospel; simplify wherever they pull you toward features. Log what you simplify.
3. WO1's engine skeleton code.

## The flow this implements (from the boss, 2026-12-24)

- The daily scan keeps running (outside this repo, unchanged). Its leads enter the engine and wait in a pipeline.
- Leads come through the pipeline one at a time and land in the cockpit one at a time.
- While Kev works one lead (editing a cover letter, whatever it needs), the next lead is getting ready.
- A lead that needs no writing (auto lead) goes straight through the pipeline already filled and just bings past — human sees it happened, nothing to do.

## Deliverables

- [ ] sqlite store (per D3: engine is the sole writer, `var/jobhunter.db`, env `JH_DB_PATH`): a `leads` table — id, url, kind, state, payload (JSON), created/updated timestamps. Keep the columns minimal; add more only when a feature needs them.
- [ ] Minimal states: `New → Preparing → Ready → Now → Done | Skipped`. Transitions are the only way state changes; each transition is recorded so the history is inspectable (events or an audit column — pick the simpler one and record it).
- [ ] WIP-1: at most one lead in `Now`. Taking a lead while one is in `Now` is rejected. The engine advances `New → Preparing → Ready` without the human; what "preparing" does per lead is a feature concern — for now it is a no-op that marks the lead ready (auto-classify: needs-writing vs auto is WO4's job).
- [ ] Minimal HTTP API on 127.0.0.1:8787: `POST /leads` (intake), `GET /now` (current lead or null), `GET /next` (next ready lead, for the "getting ready" strip), `POST /leads/:id/take`, `POST /leads/:id/done`, `POST /leads/:id/skip`. Nothing more — no WS, no snapshot endpoint, no claims.
- [ ] Config from env only (`JH_DB_PATH`, port). No profile loading yet — that arrives with the feature that needs it.

## Constraints

- Engine never does browser work, never writes prose (D9). Unchanged.
- If WO1's contracts (api.md's bigger surface, lead-model.md's five kinds and station chains) push you to build more than this, trim them and log the trim in DECISIONS.md. The contracts serve the code, not the reverse.

## Out of scope

Tool dispatch, the scan, the app, any lead-kind-specific behavior, WS, ticklers, anything with the word "claim" in it.

## Verify

1. `cargo test` — transition rules, WIP-1 rejection, intake → now → done flow
2. `cargo clippy -- -D warnings` and `cargo fmt --check`
3. `scripts/` curl smoke: POST a lead, GET /now, take it, done it — paste the transcript into DECISIONS.md

## Handoff

Append a dated entry to docs/DECISIONS.md: what you simplified from the WO1 contracts, the state set you kept, and what the next WO must know.
