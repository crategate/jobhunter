# WO4: Scan Intake — Leads Enter The Pipeline
Status: Not started | Decided: 2026-12-24 (revised)

## Mission

The existing daily scan keeps doing what it does. Its output lands in the engine as leads, one at a time, and auto leads flow straight through.

## Read first

1. `docs/DECISIONS.md`
2. The scan's output format, read-only: `~/Documents/jobhunt/` (leads files / tracker — look, don't touch; ask the boss if the format is unclear rather than guessing)
3. WO2's intake endpoint

## Deliverables

- [ ] A small ingestion path — an engine command, a script, or a watched file; pick the simplest that works — that reads the scan's newest leads and POSTs them to `POST /leads`. Idempotent: re-running it does not duplicate leads (match on url).
- [ ] Minimal classification at intake: does this lead need human writing, or is it an auto lead? For now: a lead is auto if the scan says it needs nothing written; otherwise it needs human writing. Store that on the lead.
- [ ] Auto leads flow `New → Preparing → Ready → Done` without stopping (per the boss: they bing right through, already filled from their time in the pipeline). The human sees them in history, not in Now. If "already filled" needs tool work, stub it and record what's stubbed — the real filling is a feature session.
- [ ] A DECISIONS.md entry documenting exactly what scan artifact you coupled to (path + format), so the scan side can evolve without silent breakage.

## Constraints

- `~/Documents/jobhunt` is read-only input. The daily-scan skill itself is not modified here.
- No new lead states. No new API endpoints beyond what intake strictly needs.

## Out of scope

Running or scheduling the scan; tool dispatch; any UI; kind-specific behavior; follow-ups.

## Verify

1. `cargo test` still green
2. Run intake against the scan's real current output; leads appear via `GET /next`; auto leads show as Done in history — paste the transcript into DECISIONS.md

## Handoff

Append a dated entry to docs/DECISIONS.md: the coupling documented, what's stubbed, what the first feature session must know.
