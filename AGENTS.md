# AGENTS.md

Working rules for every session in this repo. Read `docs/work-orders/00-INDEX.md` and `docs/DECISIONS.md` before doing work.

## What this is

A three-runtime job-hunt cockpit. `engine/` (Rust) owns all state and dispatch. `tools/` (Python) are actuators. `app/` (React/TS) is the display and writing surface. The normative contracts live in `docs/contracts/`. Code binds to the contracts, not to memory.

## Boundary invariants (D9)

- The engine never does browser work and never writes prose.
- Tools never decide anything and never write state. They take a JSON job spec on stdin and print a JSON result on stdout (see `docs/contracts/tool-cli.md`).
- The app never stores state. Its store mirrors the engine API.

## No PII in the repo

Never commit profile data, resume content, or private jobhunt notes. The repo ships `profile.example/` with obviously fake placeholder content. A real profile lives outside the repo (default `~/Documents/jobhunt/profile`, env `JH_PROFILE_DIR`). Treat anything resembling PII found in a diff as a bug.

## Handoff protocol

Work proceeds through the work orders in `docs/work-orders/00-INDEX.md`. Every session appends a dated entry to `docs/DECISIONS.md` (Decisions / Deviations / Learnings / Impact on later WOs). Contract deviations require updating the contract doc and the entry, naming the affected WOs.

## Verification culture

A change is done when the verification commands in the work order have run and their output is in the record, not when the code looks right. If a claim about the system cannot be re-derived from artifacts on disk, it does not count. See the Verify section of your work order.
