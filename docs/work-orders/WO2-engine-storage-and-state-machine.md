# WO2: Engine Storage and State Machine
Status: Not started | Decided: 2026-12-24

## Mission
Build the engine's heart: the sqlite event log and the typed lead state machine that make illegal states unrepresentable. Everything downstream — dispatch, API, app — reads state through what this WO builds.

## Read first (numbered)
1. `docs/contracts/lead-model.md`
2. `docs/contracts/event-envelope.md`
3. `bulletproof-rust-web` references/domain-modeling.md — `/home/kev/dev/bookshelf/skills/bulletproof-rust-web/references/domain-modeling.md`

## Skills to load
- bulletproof-rust-web — `/home/kev/dev/bookshelf/skills/bulletproof-rust-web/SKILL.md`
- test-driven-development — `/home/kev/dev/bookshelf/skills/test-driven-development/SKILL.md`
- principle-type-system-discipline — `/home/kev/dev/bookshelf/skills/principle-type-system-discipline/SKILL.md`
- principle-separate-before-serializing-shared-state — `/home/kev/dev/bookshelf/skills/principle-separate-before-serializing-shared-state/SKILL.md`
- rust-async-internals — `/home/kev/dev/bookshelf/skills/rust-async-internals/SKILL.md`

## Deliverables (checkbox list, exactly these items, keep the parenthetical detail)
- [ ] `engine/src/domain/` — Lead, LeadKind, Station types. Station as a per-kind pairing such that a FormFill station cannot be held by an EmailDraft lead — at compile time where feasible, else a typed error at transition time. LeadId newtype. TransitionError enum with one variant per illegal case.
- [ ] `engine/src/store/` — rusqlite connection module with embedded migrations: schema_migrations table; events (event_id, lead_id, seq, at, actor, type, payload_json); leads projection (id, kind, station, priority, follow_up_due, payload_json, updated_seq); jobs table stub left for WO3. Single-writer enforcement: one Store handle, ownership-guarded so only the engine thread/task can hold it.
- [ ] Transition engine: `apply(event)` appends to events then projects into leads; `transition(lead, target, actor)` validates legality against the contract's legal-transition table and returns Result. State must always be re-derivable by folding a lead's events from seq 0.
- [ ] Profile loader: reads JH_PROFILE_DIR (candidate-facts.yaml, rubric.md, strategy.md) into typed structs at startup; a missing or malformed profile is a clean startup error naming the env var and file.
- [ ] Tests (in-module or tests/): round-trip projection test; illegal-transition refusal tests covering every lead kind; fold-events equivalence test (projection equals fold from 0 after random valid transition sequences).

## Constraints
- The engine is the only writer of the sqlite file; enforce structurally, not by convention.
- No HTTP, no process spawning, no async in this WO beyond what rusqlite needs — pure domain + store.
- All SQL lives in the store module, parameterized only.
- Newtypes for domain values; TryFrom for anything parsed from storage or disk.

## Out of scope
Dispatch and the tool runner (WO3); the API server (WO5); real Python tools (WO4); the claims surface (WO9).

## Verify (numbered)
1. `cargo test` — all tests green, including the fold-equivalence property test
2. `cargo clippy --all-targets -- -D warnings`
3. `cargo fmt --check`
4. `JH_DB_PATH=$(mktemp) cargo run --bin jh-engine` boots, loads (or cleanly errors on) the profile, and exits

## Handoff
Append a dated entry to docs/DECISIONS.md with Decisions / Deviations / Learnings / Impact on later WOs. If you changed a contract doc, list the affected WOs.

## Open decisions (bullets)
- Exact compile-time encoding of kind↔station pairing (nested enums vs typestate generics — pick the one a mid-level Rust dev can read in one pass; record the choice and why).
- Event type registry: closed enum in Rust mirroring the contract's registry vs stringly-typed with validation (record the choice).
- Whether Store is a struct with methods or a trait with a sqlite impl (record the choice; bias to concrete struct until a second impl exists).
