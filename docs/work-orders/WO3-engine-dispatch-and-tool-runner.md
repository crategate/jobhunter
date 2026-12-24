# WO3: Engine Dispatch and Tool Runner
Status: Not started | Decided: 2026-12-24

## Mission

Build the machine lane: a scheduler that finds actionable leads, spawns the right Python tool for each station, and records outcomes as transitions — idempotently, so crashes and retries converge to the same state.

## Read first

1. `docs/contracts/tool-cli.md`
2. `docs/contracts/lead-model.md`
3. WO2's store and domain code (engine/src/store, engine/src/domain)

## Skills to load

- principle-make-operations-idempotent — `/home/kev/dev/bookshelf/skills/principle-make-operations-idempotent/SKILL.md`
- rust-async-internals — `/home/kev/dev/bookshelf/skills/rust-async-internals/SKILL.md`
- test-driven-development — `/home/kev/dev/bookshelf/skills/test-driven-development/SKILL.md`

## Deliverables

- [ ] Jobs table semantics: job_id idempotency key = stable hash of (lead_id, station, action, input_hash); unique constraint; a job that already succeeded never re-runs, and re-dispatching an in-flight job returns the existing job.
- [ ] Scheduler tick (tokio): scan leads whose station has an automatable action and no conflict with a lead currently at a human station; dispatch with bounded concurrency (configurable, default 2); the tick is a pure function of store state plus a clock, safe to run every N seconds.
- [ ] Tool runner: spawn `python -m tools.<name> run`, write the job JSON to stdin, read stdout JSON, enforce a per-job timeout, map exit codes to transitions per the lead-model contract (0 = advance, 2 = typed failure transition, 1 = retryable crash), and kill orphan child processes on engine shutdown (graceful shutdown path).
- [ ] Retry policy: exponential backoff on crash/timeout, max attempts configurable (default 3); exhausting attempts transitions the lead to NeedsAgent with the last error preserved as an event payload.
- [ ] Event recording: every dispatch, result, and transition is an event; the leads projection updates only through the WO2 transition engine.
- [ ] Tool registry: a static mapping station-action → tool name (Classify → parse_check, Extract → form_snapshot, Prefill → form_fill, and so on as defined in the contract); unknown mappings are a startup error, never a runtime surprise.

## Constraints

- The machine lane never advances a lead past a human station: HumanReview, HumanEdit, and Approve-only transitions accept only human actors.
- The runner must tolerate a tool that hangs, dies mid-write, or prints garbage: every outcome is one of the three exit-code paths or a timeout.
- No business logic in the runner beyond exit-code mapping and retry counting; per-station result interpretation lives in one explicit, testable function.

## Out of scope

The axum server (WO5); real form_fill integration (WO7); the claims surface (WO5 stubs, WO9 completes); the tickler loop for follow_up_due (WO8 if needed — record where it lands).

## Verify

1. `cargo test` — including a fake-tool integration test (a shell echo script registered as a tool) proving: dispatch → success transition; crash → retry → NeedsAgent after max attempts; a second tick does not duplicate a succeeded job; a hung tool is killed at timeout.
2. `cargo clippy --all-targets -- -D warnings`
3. `cargo fmt --check`

## Handoff

Append a dated entry to docs/DECISIONS.md with Decisions / Deviations / Learnings / Impact on later WOs. If you changed a contract doc, list the affected WOs.

## Open decisions

- Scheduler as an explicit timer task vs driven by a notify channel on every state change (record the choice).
- Where per-job timeout and backoff constants live (config file vs code constants — record the choice).
- Exact stage-status fields written for the app's stage panel (record them; WO6/WO7 consume them).
