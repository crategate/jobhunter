# WO4: Scan Intake — Leads Enter The Pipeline
Status: Done | Decided: 2026-12-24 (revised)

## Mission

The existing daily scan keeps doing what it does. Its output lands in the engine as leads, one at a time, and auto leads flow straight through.

## Read first

1. `docs/DECISIONS.md`
2. The scan's output format, read-only: `~/Documents/jobhunt/` (leads files / tracker — look, don't touch; ask the boss if the format is unclear rather than guessing)
3. WO2's intake endpoint

## Deliverables

- [x] A small ingestion path — an engine command, a script, or a watched file; pick the simplest that works — that reads the scan's newest leads and POSTs them to `POST /leads`. Idempotent: re-running it does not duplicate leads (match on url).
- [x] Minimal classification at intake: does this lead need human writing, or is it an auto lead? For now: a lead is auto if the scan says it needs nothing written; otherwise it needs human writing. Store that on the lead.
- [x] Auto leads flow `New → Preparing → Ready → Done` without stopping (per the boss: they bing right through, already filled from their time in the pipeline). The human sees them in history, not in Now. If "already filled" needs tool work, stub it and record what's stubbed — the real filling is a feature session.
- [x] A DECISIONS.md entry documenting exactly what scan artifact you coupled to (path + format), so the scan side can evolve without silent breakage.
- [x] Extend `scripts/smoke.sh` — currently covers only the original six endpoints — to also exercise `GET /leads`, `GET /leads/{id}/events`, and WS `/events` (a `changed` notice after a mutation). Foundation work added these routes; WO4 owns bringing the smoke script up to the nine-endpoint surface.

## Constraints

- `~/Documents/jobhunt` is read-only input. The daily-scan skill itself is not modified here.
- No new lead states. The history endpoints (`GET /leads`, `GET /leads/{id}/events`) were added as foundation on 2026-12-25 (boss directive), so this WO's "no new API endpoints" constraint no longer applies to them — auto leads should surface through `GET /leads?state=Done`.

## Out of scope

Running or scheduling the scan; tool dispatch; any UI; kind-specific behavior; follow-ups.

## Verify

1. `cargo test` still green; `scripts/smoke.sh` clean against the full nine-endpoint surface
2. Run intake against the scan's real current output; leads appear via `GET /next`; auto leads show as Done in history — paste the transcript into DECISIONS.md

## Handoff

Append a dated entry to docs/DECISIONS.md: the coupling documented, what's stubbed, what the first feature session must know.
