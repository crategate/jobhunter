# Work-order index

The map. Read `docs/DECISIONS.md` in full before any work — it is short and holds every decision and deviation so far.

## How to run a session

1. Read this file, the design doc (`docs/design/2026-12-24-cockpit-architecture-design.md`), and `docs/DECISIONS.md`.
2. Read your work-order file under `docs/work-orders/`.
3. Do the work. Mechanical file creation and rote edits go to the `local-worker` subagent with near-complete work orders (see your global AGENTS.md); keep this session for decisions and review.
4. Run your work order's Verify commands. No output in the record, no done.
5. Append a dated entry to `docs/DECISIONS.md` (Decisions / Deviations / Learnings / Impact on later WOs).
6. Stop. If you found something that affects later work, it goes in the DECISIONS entry, not in unrequested work.

> These work orders cover the foundation only. Features are decided one at a time in their own sessions with the boss — a session that arrives with a pre-baked feature design has already failed. When a design question comes up that the boss hasn't answered, ask it; do not fill the gap with a "sensible default" and move on.

## The flow every work order serves

The daily scan keeps running (outside this repo). Its leads enter the engine and wait in a pipeline. Leads come through the pipeline **one at a time** and land in the cockpit **one at a time**. While Kev works one lead (editing a cover letter, whatever it needs), the next lead is getting ready. A lead that needs no writing (auto lead) goes straight through already filled — it bings past, the human sees it happened, nothing to do.

## The work-order table

| WO | File | Mission | Depends on | Status |
|----|------|---------|------------|--------|
| WO1 | WO1-contracts-and-skeleton.md | Contracts + monorepo skeleton | none | Done |
| WO2 | WO2-engine-core.md | Leads exist, pipeline moves, one at a time lands in the cockpit | WO1 | Done |
| WO3 | WO3-app-shell.md | Minimal cockpit: current lead on screen, next getting ready | WO2 | Next |
| WO4 | WO4-scan-intake.md | Scan output lands in the engine; auto leads flow through | WO2 | |
| WO5 | WO5-feature-sessions.md | Placeholder — features begin, decided per session | WO3+WO4 | |

## Running order

WO1 (done) → WO2 → WO3 and WO4 (either order, serial sessions) → feature sessions one at a time, each decided with the boss in that session.

## Verification culture

A work order is done when its Verify commands have run and their output is in the record, not when the code looks right. If a claim about the system cannot be re-derived from artifacts on disk, it does not count.
