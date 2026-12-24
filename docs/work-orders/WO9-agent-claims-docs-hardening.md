# WO9: Agent Claims, Docs, Hardening
Status: Not started | Decided: 2026-12-24

## Mission

Make the rare-agent path real end to end, and make the repo legible to a stranger and to future sessions: claims flow proven under contention, portfolio-grade docs, and one verify gate that runs everything.

## Read first

1. Everything under docs/ — this WO reviews the whole
2. WO5's claims endpoints; WO3's NeedsAgent transition path

## Skills to load

- technical-writing — `/home/kev/dev/bookshelf/skills/technical-writing/SKILL.md`
- how — `/home/kev/dev/bookshelf/skills/how/SKILL.md`
- correct — `/home/kev/dev/bookshelf/skills/correct/SKILL.md`
- interrogate — `/home/kev/dev/bookshelf/skills/interrogate/SKILL.md`

## Deliverables

- [ ] NeedsAgent end-to-end: a lead parked by WO3's max-attempts path, an agent-side claiming artifact (`scripts/claim-and-resolve.sh` or an OpenCode-loadable skill file — decide, record) that lists NeedsAgent leads via POST /claims, claims one atomically, does the improvised work, and resolves with a transition; a test with two concurrent claimers proving single-winner semantics.
- [ ] Root `README.md`: what this is, the architecture diagram, the three-runtime boundary table, dev quickstart (build engine, build app, launch Brave with the remote-debugging flag, run one lead), and the explicit line that personal config lives in a private profile dir. Portfolio-grade but honest about rough edges — list known limitations in a short section.
- [ ] Root `AGENTS.md` finalized: session rules, the handoff protocol, verification culture, and the harness standing rules that apply (plain WebFetch/WebSearch verification only; web_reader MCP untrusted; empty scan tables valid).
- [ ] `RUNBOOK.md`: the daily operator loop — start the engine, start the app, launch Brave with the CDP flag, work leads one at a time, shut down cleanly, back up the sqlite file.
- [ ] `scripts/verify.sh`: the full gate — cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test, npm run lint, npm run build, pytest. Exits nonzero on the first failure, prints what passed. This script is the definition of done for every future session.
- [ ] One adversarial self-review pass over the merged whole in interrogate posture: hunt blind spots (what happens when Brave is not running, when the profile dir is missing, when the DB is corrupted, when a tool regresses). Every finding is either fixed or filed in README's known-limitations — none silently dropped.
- [ ] `docs/DECISIONS.md` hygiene: confirm every prior WO left its entry; append this WO's.

## Constraints

- The claims artifact is for agents, not humans: it documents the actor contract (claim → work → resolve with evidence in the payload) and nothing else.
- Docs must contain zero PII and zero private-book content; the profile boundary line in README is the enforcement story.
- verify.sh must run on a clean checkout with only the documented prerequisites (rust toolchain, node, python+venv).

## Out of scope

Git tagging/release engineering; CI setup; license selection; onboarding wizards; multi-user anything — all deferred deliberately, listed in README's roadmap section if at all.

## Verify

1. `scripts/verify.sh` green from a clean checkout (paste full output into DECISIONS.md)
2. The two-claimer test green
3. A fresh-session smoke: the README quickstart followed literally gets engine + app + Brave running (have a second session do it, or simulate with an empty env)
4. `grep -ri` for known PII strings and private-book terms returns nothing (paste the command and empty output)

## Handoff

Append a dated entry to docs/DECISIONS.md with Decisions / Deviations / Learnings / Impact on later WOs. If you changed a contract doc, list the affected WOs.

## Open decisions

- Known-limitations list contents (record what the interrogate pass found and what got filed).
- Claims artifact shape: shell script vs OpenCode skill file (record the choice and why).
- Whether verify.sh also runs the Playwright e2e suite (record the choice; bias yes if it is stable).
