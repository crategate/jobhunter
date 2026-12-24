# WO4: Python Tools Packaging
Status: Not started | Decided: 2026-12-24

## Mission

Turn the proven Python tools into actuators: uniform CLI contract, profile-injected facts, zero PII in the repo. This is a port-and-repackage, not a rewrite — the tools' behavior is battle-tested and must not change.

## Read first

1. `docs/contracts/tool-cli.md`
2. Source tools, read-only, at `~/Documents/jobhunt/tools/` — form_fill.py, form_snapshot.py, parse_check.py, candidate_facts.py. Copy; never modify the source directory.

## Skills to load

- systematic-debugging — `/home/kev/dev/bookshelf/skills/systematic-debugging/SKILL.md`
- test-driven-development — `/home/kev/dev/bookshelf/skills/test-driven-development/SKILL.md`
- principle-fix-root-causes — `/home/kev/dev/bookshelf/skills/principle-fix-root-causes/SKILL.md`
- how — `/home/kev/dev/bookshelf/skills/how/SKILL.md`

## Deliverables

- [ ] `tools/` package in the repo containing ported: form_fill.py, form_snapshot.py, parse_check.py, plus a new `profile.py` loader. The old ad-hoc CLIs in ~/Documents/jobhunt stay untouched — no caller migration yet.
- [ ] Every ported tool exposes `run(job: dict) -> dict` and the `python -m tools.<name> run` CLI per the contract (JSON on stdin, JSON on stdout, exit codes 0/2/1). Shared CLI plumbing lives in one module, not copy-pasted per tool.
- [ ] `candidate_facts.py` PII eliminated: all personal facts load from `JH_PROFILE_DIR/candidate-facts.yaml` via `profile.py`; a grep of the repo proves no real PII strings remain (list the exact strings grepped for in the DECISIONS entry — first names, last names, street, city, phone, email — sourced from the private profile, never written into the repo).
- [ ] form_fill adaptation: CDP endpoint and target URL arrive in the job spec (cdp_endpoint, lead.url) instead of being caller-managed; the venv-re-exec bootstrap is replaced by a declared dependency in pyproject.toml; preserved verbatim: guarded submit (never submits prose on lane 'auto'), the DEAD_STRONG/DEAD_WEAK/CONFIRM regexes, and confirmation scrape. New: a `dry_run: true` job flag that stops before submit and reports exactly what would have been submitted.
- [ ] Fixture test: a local HTML form fixture and a pytest suite proving inspect → fill → dry_run produces a deterministic diff report; form_snapshot works against a file:// fixture without a browser; the CDP-dependent path is covered by a mocked CDP client, not a live browser.
- [ ] `pyproject.toml` with pinned deps and a `pytest` config; ruff configured.

## Constraints

- Behavior preservation beats elegance: if a ported tool behaves differently from the original on the same input, that is a bug, full stop.
- The repository must stay PII-free at every commit; run the PII grep before declaring done.
- Tools never write state, never read files outside the profile dir, scratch dir, and the posting URL.
- `~/Documents/jobhunt` is read-only input for this WO.

## Out of scope

lanes.py, email_discovery.py, gmail_drafts.py (WO8); variant/, letter_batch.py (until needed); any Rust work; changing anything under ~/Documents/jobhunt.

## Verify

1. `pytest` green
2. `echo <fixture-job.json> | python -m tools.form_fill run` exits 0 and the dry_run report matches the expected diff
3. `ruff check` and `ruff format --check` clean
4. PII grep returns nothing (paste the grep command and its empty output into the DECISIONS entry)

## Handoff

Append a dated entry to docs/DECISIONS.md with Decisions / Deviations / Learnings / Impact on later WOs. If you changed a contract doc, list the affected WOs.

## Open decisions

- Scratch dir layout for tool side-effects (record the choice; default: a per-job tmpdir the engine cleans).
- How dry_run reports its diff (unified diff string vs structured field list — record the choice; the app's review view consumes it in WO7).
