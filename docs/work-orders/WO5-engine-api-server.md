# WO5: Engine API Server
Status: Not started | Decided: 2026-12-24

## Mission

The cockpit's window: a localhost axum HTTP + WebSocket API serving state to the app, accepting human commands, and exposing the claims surface agents use. Everything here is a thin adapter over WO2's transition engine and WO3's scheduler — zero business logic in handlers.

## Read first

1. `docs/contracts/api.md` (the surface you are implementing)
2. WO2's domain and store code
3. WO3's scheduler (human commands and tick interaction must be safe)
4. bulletproof-rust-web references/http-layer.md and references/error-handling.md — `/home/kev/dev/bookshelf/skills/bulletproof-rust-web/references/http-layer.md`, `/home/kev/dev/bookshelf/skills/bulletproof-rust-web/references/error-handling.md`

## Skills to load

- bulletproof-rust-web — `/home/kev/dev/bookshelf/skills/bulletproof-rust-web/SKILL.md`
- principle-boundary-discipline — `/home/kev/dev/bookshelf/skills/principle-boundary-discipline/SKILL.md`
- rust-async-internals — `/home/kev/dev/bookshelf/skills/rust-async-internals/SKILL.md`
- test-driven-development — `/home/kev/dev/bookshelf/skills/test-driven-development/SKILL.md`

## Deliverables

- [ ] axum server on 127.0.0.1:8787 serving: GET /snapshot (now_lead, queue grouped by kind then station, stage status from WO3's runner); GET /leads/:id including event history; POST /leads/:id/commands with the contract's command enum (Approve/Skip/Submit/MarkDead/RequestAgent) and per-command payload validation; WS /events streaming new events with replay from a client-supplied seq on connect.
- [ ] Human commands route through the WO2 transition engine with actor = human; a command that is illegal in the lead's current station returns a shaped 409 with the legal commands listed — never a silent no-op.
- [ ] Claims surface, basic flow: POST /claims atomically claims one NeedsAgent lead (single-winner — concurrent claimers, one wins, the rest get an empty result); POST /claims/:id/resolve records the agent's outcome as a transition with actor = agent:<id>. WO9 completes the semantics; the atomicity is proven here.
- [ ] CORS restricted to localhost origins; all error bodies are `{error: {code, message}}` DTOs — internal error details are logged, never returned.
- [ ] Graceful shutdown: stop accepting, drain in-flight tool jobs via WO3's kill path, close the DB, exit.
- [ ] Separate types per boundary: request DTOs, response DTOs, domain types — bridged with From/TryFrom; request DTOs validated before touching the domain.

## Constraints

- Thin handlers: extract, validate, call one engine method, respond. 5–20 lines. No SQL, no transition rules in the API layer.
- The WS feed must not lose events across reconnects: replay-then-live, and the client can detect gaps by seq.
- No auth beyond localhost binding by design; document that choice in code and DECISIONS.md (binding + CORS is the security boundary; do not add tokens).

## Out of scope

The agent-side claiming skill/script (WO9); OpenAPI generation; rate limiting; any app work.

## Verify

1. `cargo test` — axum oneshot handler tests for every endpoint plus one real-socket integration test: snapshot → command → observe the event on a WS connection
2. Two concurrent POST /claims in a test: exactly one wins
3. `scripts/api-smoke.sh` green against a running engine (paste its output into the DECISIONS entry)
4. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`

## Handoff

Append a dated entry to docs/DECISIONS.md with Decisions / Deviations / Learnings / Impact on later WOs. If you changed a contract doc (the /snapshot shape is the likely one), list the affected WOs.

## Open decisions

- Exact /snapshot JSON shape — settle it here and mark api.md final (WO6 and WO7 consume it).
- WS protocol detail: JSON-per-message vs a small envelope — record the choice in api.md.
- Whether commands return the resulting lead state or just acceptance — record the choice.
