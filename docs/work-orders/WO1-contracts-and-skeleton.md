# WO1: Contracts and Skeleton
Status: Done (2026-12-24) — see the WO1 entry in docs/DECISIONS.md. Note: this work order predated the minimization pass; its contracts are provisional scaffolding. Later WOs (and feature sessions) should simplify them freely and log changes in DECISIONS.md, not treat them as gospel.

## Mission
Turn the decided architecture into normative contract docs and a building monorepo skeleton. Nothing proceeds without this; every later WO codes against these contracts, not against memory.

## Read first
1. `docs/design/2026-12-24-cockpit-architecture-design.md`
2. `docs/DECISIONS.md` (the D1-D12 fixed points)

## Skills to load
One bullet per skill, name — path:
- architect — `/home/kev/dev/bookshelf/skills/architect/SKILL.md`
- writing-plans — `/home/kev/dev/bookshelf/skills/writing-plans/SKILL.md`
- principle-model-the-domain — `/home/kev/dev/bookshelf/skills/principle-model-the-domain/SKILL.md`
- principle-type-system-discipline — `/home/kev/dev/bookshelf/skills/principle-type-system-discipline/SKILL.md`
- technical-writing — `/home/kev/dev/bookshelf/skills/technical-writing/SKILL.md`
- statechart — `/home/kev/dev/bookshelf/skills/statechart/SKILL.md`

## Deliverables
- [ ] `docs/contracts/lead-model.md` — normative lead model: the LeadKind tagged union; per-kind station chains exactly as in the design doc; the legal-transition table (from-station × to-station × allowed actor: engine, tool:<name>, agent:<id>, or human); WIP-1 semantics for human stations; priority and follow_up_due semantics; aging tickler rule (a lead in AwaitingReply or any waiting state with follow_up_due in the past resurfaces at the top of the queue). Include one Mermaid state diagram per lead kind.
- [ ] `docs/contracts/event-envelope.md` — event fields: event_id (uuid), lead_id, seq (per-lead monotonic), at (RFC 3339 timestamp), actor (enum: engine | tool:<name> | agent:<id> | human), type (snake_case string from a closed registry listed in this doc), payload (JSON object, per-type schema). Ordering guarantee: events totally ordered per lead by seq; global order by (at, event_id) is best-effort. Projection rule: leads-table state must equal folding that lead's events from seq 0; WO2 proves this with a test.
- [ ] `docs/contracts/tool-cli.md` — the tool CLI contract: invocation `python -m tools.<name> run` with a JSON job spec on stdin; JSON result on stdout; exit codes 0 = ok, 2 = expected failure (result JSON carries an error object), 1 = crash (engine treats as retryable). Job spec required fields: job_id (engine-generated idempotency key), profile_dir, cdp_endpoint (nullable string), lead (id, kind, station, url, payload_json). Result schema: ok boolean, station_result (per-tool object), error (nullable {code, message, details}). One worked example with form_fill: a Prefill job spec and its dry_run result. Tools are pure: no state writes, no writes outside a scratch dir, network only to cdp_endpoint and the posting URL.
- [ ] `docs/contracts/api.md` — the API surface served by the engine on 127.0.0.1:8787: GET /snapshot (now_lead, queue grouped by kind then station, stage status; mark the exact shape provisional until WO5 finalizes); GET /leads/:id (lead + event history); POST /leads/:id/commands with command enum Approve {notes?}, Skip {reason}, Submit, MarkDead {reason}, RequestAgent {why} — payload validation rules per command; WS /events streaming new events with replay from a client-supplied seq on connect; POST /claims and POST /claims/:id/resolve (shape provisional until WO9). Error bodies are `{error: {code, message}}` only, never internals.
- [ ] `engine/` skeleton — cargo init, crate name jh-engine, src/main.rs stub printing name and version, `cargo build` green.
- [ ] `app/` skeleton — Vite react-ts scaffold, TypeScript strict, zustand installed, `npm run build` green.
- [ ] `tools/` skeleton — pyproject.toml plus a tools/ package with __main__.py; `python -m tools version` prints a version string.
- [ ] `profile.example/` — candidate-facts.yaml, rubric.md, strategy.md with obviously fake placeholder content.
- [ ] `.gitignore` — engine/target/, app/node_modules/, var/, profile/, *.db, .venv*/
- [ ] Root `AGENTS.md` — runtime boundary invariants (engine never does browser work or writes prose; tools never decide anything; app never stores state), no-PII rule with the profile.example pointer, handoff protocol pointer to docs/DECISIONS.md, verification-before-completion culture.

## Constraints
- Contracts are normative and language-neutral: they name shapes and rules, never Rust- or TS-specific types. Implementation WOs bind them.
- No real PII anywhere in the repo; profile.example content must be obviously fake (Jane Doe style).
- Keep the skeleton a skeleton: stubs build, nothing dispatches, nothing renders beyond a hello.

## Out of scope
Any engine logic beyond stubs; any app UI beyond the scaffold default; porting any Python tool (WO4); the API server itself (WO5).

## Verify
1. `cargo build` (in engine/)
2. `npm ci && npm run build` (in app/)
3. `python -m tools version`
4. `ls docs/contracts/` shows exactly the four contract files
5. `git status` shows only intended files (no target/, node_modules/, var/)

## Handoff
Append a dated entry to docs/DECISIONS.md with Decisions / Deviations / Learnings / Impact on later WOs. If you changed a contract doc, list the affected WOs.

## Open decisions
- Final port number (default 8787 unless taken).
- Exact /snapshot shape (flat vs nested — record in api.md).
- Whether the command enum needs a generic Note command — decide no; notes ride on transitions as payloads. Record the call in DECISIONS.md.
