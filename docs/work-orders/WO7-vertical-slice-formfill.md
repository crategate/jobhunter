# WO7 — Vertical Slice: FormFill End-to-End

**Status:** Ready
**Mission:** Deliver the first complete vertical slice: a user pastes a job description URL, the app fetches and parses it, the engine generates a FormFill lead with field-level provenance, the user reviews and edits in the right pane (Brave CDP), stages changes, and submits — all with dry_run default, a rubric key, and Playwright e2e validation.

## Read first
- `/home/kev/dev/bookshelf/skills/principle-sequence-verifiable-units/SKILL.md`
- `/home/kev/dev/bookshelf/skills/principle-prove-it-works/SKILL.md`
- `/home/kev/dev/bookshelf/skills/verification-before-completion/SKILL.md`
- `/home/kev/dev/bookshelf/skills/systematic-debugging/SKILL.md`
- `/home/kev/dev/bookshelf/skills/playwright-e2e/SKILL.md`
- `/home/kev/dev/jobhunter/docs/work-orders/WO3-engine-api-contract.md` — engine HTTP/WS API
- `/home/kev/dev/jobhunter/docs/work-orders/WO4-tools-pipeline.md` — tools/ pipeline contract
- `/home/kev/dev/jobhunter/docs/work-orders/WO5-app-shell.md` — app/ shell and routing
- `/home/kev/dev/jobhunter/docs/work-orders/WO6-web-app-skeleton.md` — web app skeleton

## Skills to load
- playwright-e2e (harness skill)
- verification-before-completion (harness skill)
- principle-prove-it-works (harness skill)
- systematic-debugging (harness skill)
- principle-sequence-verifiable-units (harness skill)

## Deliverables
- [ ] **Engine: FormFill lead kind**
  - [ ] Engine recognizes `lead_kind = "FormFill"` in the typed union
  - [ ] `POST /leads` accepts a `job_url` string and returns a generated FormFill lead with fields: `company`, `role`, `location`, `salary_range`, `skills_required`, `experience_level`, `cover_letter_template`
  - [ ] Each field carries a `provenance` object: `source` (url/extracted/derived), `confidence` (0.0–1.0), `original_text` (quoted snippet), `extracted_at` (ISO 8601)
  - [ ] Engine returns WS event stream with per-field update events as extraction progresses
- [ ] **Tools: Job description fetcher**
  - [ ] `tools/fetch_job.py` CLI entrypoint accepts `--url` flag, fetches page, extracts job metadata (company, role, location, salary, skills, experience)
  - [ ] Falls back to generic HTML parsing if structured data (JSON-LD) unavailable
  - [ ] Outputs JSON to stdout conforming to engine's expected input schema
  - [ ] CLI exit code 0 on success, non-zero on failure with stderr message
- [ ] **Engine: Tools integration**
  - [ ] Engine's `POST /leads` calls `tools/fetch_job.py` via subprocess (or gRPC if WO4 defines it)
  - [ ] Engine parses tools output, constructs FormFill lead with provenance metadata
  - [ ] Engine stores lead in engine's state (in-memory or file-backed per WO3)
  - [ ] Engine emits WS events for lead created, fields extracted, extraction complete
- [ ] **App: Job URL input view**
  - [ ] App renders input form with URL field and "Generate" button in left pane
  - [ ] On submit, app calls `POST /leads` with `job_url`, shows loading state
  - [ ] App subscribes to WS events, displays progress (field-by-field extraction status)
  - [ ] On lead ready, app navigates to review view
- [ ] **App: Review view with per-field provenance**
  - [ ] Right pane renders form fields with editable inputs for each extracted value
  - [ ] Each field shows provenance badge: source icon, confidence color (green ≥0.8, yellow ≥0.5, red <0.5)
  - [ ] Hovering provenance badge shows original text snippet in tooltip
  - [ ] Editing a field marks it as `user_edited` with `edited_at` timestamp
  - [ ] Field-level validation: required fields highlighted if empty
- [ ] **App: Stage panel (live)**
  - [ ] Stage panel in left pane shows staging queue as user edits fields
  - [ ] Each edit appears as a staged change with diff preview (old → new)
  - [ ] Stage panel has "Clear all" and "Undo last" actions
  - [ ] Stage panel reflects live state — no manual refresh needed
  - [ ] Stage panel persists across navigation (Zustand store)
- [ ] **App: Guarded submit flow**
  - [ ] Submit button disabled until all required fields have values
  - [ ] Submit confirms with confirmation dialog showing lead summary
  - [ ] On confirm, app calls `POST /leads/{id}/submit` with staged changes
  - [ ] Engine validates, persists lead, emits WS event `lead.submitted`
  - [ ] App navigates to lead detail view after successful submit
  - [ ] Submit failure shows error toast with actionable message (not raw engine error)
- [ ] **Dry run default with rubric key**
  - [ ] All engine operations default to `dry_run: true` unless `dry_run: false` explicitly set
  - [ ] Dry run returns computed results without persisting to disk
  - [ ] Rubric key (configurable, default "rubric") controls evaluation criteria for extraction confidence
  - [ ] Rubric key stored in engine config (file-backed per WO3), overridable via env `JH_RUBRIC_KEY`
  - [ ] Dry run mode indicated in UI (small badge or label on submit button)
- [ ] **Playwright e2e test**
  - [ ] `e2e/formfill.spec.ts` covers: URL input → extraction → review → edit → stage → submit
  - [ ] Test mocks engine WS events for deterministic timing
  - [ ] Test verifies provenance badges render with correct confidence colors
  - [ ] Test verifies stage panel updates on field edit
  - [ ] Test verifies submit guard (disabled when required fields empty)
  - [ ] Test runs headless with `playwright test formfill`
- [ ] **Integration verification**
  - [ ] End-to-end smoke test: `curl` to engine `POST /leads` with sample URL, verify response
  - [ ] Tools CLI test: `python tools/fetch_job.py --url https://example.com/job` outputs valid JSON
  - [ ] App dev server starts, navigates to formfill route, no console errors
  - [ ] WS event stream verified with browser devtools Network tab

## Constraints
- Engine lead kind must be the tagged union from WO3 — no ad-hoc structs
- Profile boundary respected: no PII in repo; profile data at `~/Documents/jobhunt/profile` (`$JH_PROFILE_DIR`)
- All engine state persisted to file (not just memory) — per WO3 contract
- App uses Zustand for stage panel state, not React context
- WS events use JSON-RPC-like envelope: `{id, method, params, result?}`
- Confidence threshold for "high confidence" badge is configurable, default 0.8
- Provenance `original_text` must be ≤200 characters (truncated if longer)
- Submit guarded: minimum required fields defined in engine schema, not hardcoded in app
- Dry run is the default; production submit requires explicit toggle or flag
- Playwright tests run against live engine (localhost:8787), not mocked HTTP

## Out of scope
- Multi-job comparison view
- Email/cover letter generation from FormFill (WO8)
- Brave CDP tab management (only URL fetch via tools/; Brave used for rendering review)
- Lead history or list view
- Export/form fill to external systems
- OAuth or auth flow
- Mobile/responsive layout

## Verify
1. `cargo test --package jh-engine --lib leads::formfill` — engine unit tests pass
2. `cargo build --package jh-engine` — engine binary compiles with no warnings
3. `python tools/fetch_job.py --url https://news.ycombinator.com` — tools CLI returns valid JSON to stdout
4. `curl -s http://localhost:8787/health` — engine health check returns 200
5. `curl -X POST http://localhost:8787/leads -H 'Content-Type: application/json' -d '{"job_url":"https://example.com","dry_run":true}'` — returns FormFill lead with provenance
6. `npx playwright test e2e/formfill.spec.ts` — Playwright e2e test passes
7. `npm run dev` — app starts, navigates to `/leads/new`, no console errors
8. Manual smoke: paste a real job URL, verify extraction → review → edit → stage → submit flow end-to-end

## Handoff
- Append a dated entry to `docs/DECISIONS.md` documenting:
  - Provenance schema decision (fields, confidence thresholds)
  - Dry run default behavior and rubric key config
  - WS event envelope format for extraction progress
  - Stage panel state management approach (Zustand slice name)
  - Any deviation from WO3/WO4/WO5/WO6 contracts
- Pass to WO8 executor with:
  - Engine `POST /leads` and `POST /leads/{id}/submit` endpoints verified
  - Tools `fetch_job.py` tested against at least 3 real job URLs
  - App review view provenance badges confirmed rendering correctly
  - Playwright e2e test green on main branch
  - DECISIONS.md updated with this handoff entry

## Open decisions
1. Should provenance `source` enum include "ai_inferred" for fields derived from context (e.g., location from company address)?
2. Is `confidence` a float (0.0–1.0) or integer percentage (0–100)? Float chosen for precision, but UI may need formatting.
3. Should stage panel show a unified diff or just old/new values? Diff is richer but more complex.
4. Dry run: should it still call tools/fetch_job.py (side effect: HTTP request) or skip entirely? Decision: call tools (extraction is cheap, side effect is read-only).
5. Rubric key: single global key or per-lead? Start with global, per-lead if WO8 needs it.
