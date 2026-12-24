# Work-order index

How to run one work-order session, the map of all work orders, and the skills each one loads. Everything a fresh session needs lives in this file and the ones it points to.

## How to run a work-order session

1. Read this file (the INDEX).
2. Read the design doc: `docs/design/2026-12-24-cockpit-architecture-design.md`. Skim for shape; do not re-litigate decisions marked Decided.
3. Read `docs/DECISIONS.md` in full. It is short and contains every decision and deviation so far.
4. Read your WO doc under `docs/work-orders/`.
5. Read every file under `docs/contracts/`. They are normative: state machine, event envelope, tool CLI, API surface.
6. Load the skills your WO lists before writing code.
7. Do the work. Mechanical file creation and rote edits go to the local-worker subagent with near-complete work orders (see your global AGENTS.md); keep this session for decisions and review.
8. Verify with the commands in your WO's Verify section. No verification output, no done.
9. Append your dated entry to `docs/DECISIONS.md` (Decisions / Deviations / Learnings / Impact on later WOs).
10. Stop. If you found something that changes a later WO, that goes in your DECISIONS entry, not in unrequested work.

> Contract deviations require updating the contract doc AND a `DECISIONS.md` entry naming the affected WOs. A session that changes a contract silently has failed.

## The work-order table

| WO | File | Mission (one line) | Depends on | Parallel with | Size |
|---|---|---|---|---|---|
| WO1 | WO1-contracts-and-skeleton.md | Normative contracts + building monorepo skeleton | none | — | M |
| WO2 | WO2-engine-storage-and-state-machine.md | sqlite event store + typed lead state machine | WO1 | WO4, WO6 | L |
| WO3 | WO3-engine-dispatch-and-tool-runner.md | Queue, scheduler, tool spawning, idempotency | WO2 | — | L |
| WO4 | WO4-python-tools-packaging.md | Port proven tools behind the CLI contract | WO1 | WO2, WO6 | L |
| WO5 | WO5-engine-api-server.md | axum HTTP+WS API, human commands, claims surface | WO2, WO3 | — | M |
| WO6 | WO6-web-app-skeleton.md | Vite/React/TS/Zustand skeleton, store mirrors API | WO1 | WO2, WO4 | M |
| WO7 | WO7-vertical-slice-formfill.md | One FormFill lead end-to-end: the heartbeat | WO3, WO4, WO5, WO6 | — | L |
| WO8 | WO8-writing-editor-and-lane-views.md | Editor modes per kind, prose lint, remaining lanes | WO7 | — | L |
| WO9 | WO9-agent-claims-docs-hardening.md | NeedsAgent claims flow, README/AGENTS.md/RUNBOOK, verify gate | WO5, WO7 | — | M |

## Running order

- Phase 0: WO1 alone. Everything depends on the contracts.
- Phase 1: WO2, WO4, WO6 in parallel sessions, each in its own git worktree (worktree-isolation skill). Merge order: WO2 first, then WO3 builds on it.
- Phase 2: WO3, then WO5, serial.
- Phase 3: WO7 alone. It joins all three runtimes; do not start it half-merged.
- Phase 4: WO8 and WO9 in parallel worktrees.

## Skills index

| WO | Skills |
|---|---|
| WO1 | architect, writing-plans, principle-model-the-domain, principle-type-system-discipline, technical-writing, statechart |
| WO2 | bulletproof-rust-web, test-driven-development, principle-type-system-discipline, principle-separate-before-serializing-shared-state, rust-async-internals |
| WO3 | principle-make-operations-idempotent, rust-async-internals, test-driven-development |
| WO4 | systematic-debugging, test-driven-development, principle-fix-root-causes, how |
| WO5 | bulletproof-rust-web (references/http-layer.md, references/error-handling.md), principle-boundary-discipline, rust-async-internals, test-driven-development |
| WO6 | typescript-best-practices, vercel-react-best-practices (harness), principle-exhaust-the-design-space, impeccable (harness) |
| WO7 | playwright-e2e, verification-before-completion, principle-prove-it-works, systematic-debugging, principle-sequence-verifiable-units |
| WO8 | impeccable (harness), design-taste-frontend (harness), principle-experience-first, principle-encode-lessons-in-structure, typescript-best-practices |
| WO9 | technical-writing, how, correct, interrogate |

## Verification culture

A work order is not done when the code is written; it is done when the Verify section's commands have run and their output is pasted into the session and the `DECISIONS.md` entry. "It compiles" is not verification. The heartbeat of this project is that every claim about the system can be re-derived from artifacts on disk.
