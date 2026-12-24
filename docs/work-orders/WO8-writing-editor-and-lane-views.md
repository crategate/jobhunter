# WO8: Writing Editor and Lane Views
Status: Not started | Decided: 2026-12-24

## Mission

Make the app the only place outbound prose is written: one editor core with a mode per lead kind, the prose lint encoded as a first-class citizen, and the remaining lanes (EmailDraft, CoverLetter, XOutreach) plus queue and aging views brought online.

## Read first

1. WO7's review view and editor placeholder (app/src/views, app/src/editor)
2. `docs/contracts/lead-model.md` — station chains for the lanes this WO wires
3. `docs/contracts/tool-cli.md` — the email tools will run behind this contract (WO4 pattern)

## Skills to load

- impeccable — (harness skill)
- design-taste-frontend — (harness skill)
- principle-experience-first — `/home/kev/dev/bookshelf/skills/principle-experience-first/SKILL.md`
- principle-encode-lessons-in-structure — `/home/kev/dev/bookshelf/skills/principle-encode-lessons-in-structure/SKILL.md`
- typescript-best-practices — `/home/kev/dev/bookshelf/skills/typescript-best-practices/SKILL.md`

## Deliverables

- [ ] Editor core in `app/src/editor/`: a controlled textarea-based editor (NO heavy rich-text dependency — justify the choice in DECISIONS.md), with per-kind chrome: EmailDraft (full letter editor with point-mapped template insertion from profile facts + the JD), CoverLetter (same core, letter layout, point outline beside it), FormFill prose blanks (small inline fields rendered inside the field table, one editor instance per blank).
- [ ] Prose lint as a pure, unit-tested module: flags em dashes (— and –), semicolons, and colons in outbound text; every violation's message names the rule and the fix ("em dash is banned in outbound text — use a comma or period"). Lint runs live while typing and gates the Approve button (hard block on errors, not warnings).
- [ ] EmailDraft lane end-to-end: port `email_discovery.py` and `gmail_drafts.py` from ~/Documents/jobhunt/tools behind the tool-cli contract (WO4 pattern; the source dir stays read-only), wire stations Research → Draft → HumanEdit → QueueSend → AwaitingReply, with follow_up_due set on QueueSend per the profile's cadence rules.
- [ ] CoverLetter lane: the Points station UI — fact points assembled from profile + JD into an outline, then the Draft station renders the outline into a letter via the profile's point-mapped template (template format decided here, recorded in DECISIONS.md, loaded from the profile dir — never hardcoded prose).
- [ ] XOutreach view: reminder card only — link, talking-point checklist loaded from the profile, and a persistent "manual lane: no automation" banner. No automation hooks of any kind; the Done transition is a human click.
- [ ] Queue views: leads grouped by kind, aging badges (days-in-station), follow-up-due section at top, Dead/Skipped archive. Queue mutations happen only through engine commands.
- [ ] Tickler behavior visible: a lead whose follow_up_due has passed appears in the follow-up section with one-click transition to the right station.

## Constraints

- The lint encodes the standing rule in structure — no documentation-only enforcement, no "trust the human" (the rule exists because batch fatigue broke it).
- The XOutreach lane has no tool registry entries, no scheduler actions, nothing an agent could claim — enforce by absence, and say so in a comment.
- All templates, cadences, and talking points load from the profile dir; the repo ships only placeholders.
- Kev writes all outbound prose himself; the app assists with templates and points but never generates prose for him (standing rule — this is a writing SURFACE, not a ghostwriter).

## Out of scope

The NeedsAgent claims flow (WO9); onboarding/packaging; mobile layout; any engine rework beyond what these lanes require (record what you did touch in DECISIONS.md).

## Verify

1. `npx vitest run` — lint unit tests (every rule fires and names itself), editor state tests, Points-outline tests
2. Playwright e2e per new view (playwright-e2e skill conventions) — green
3. One real EmailDraft lead driven to QueueSend, producing a real Gmail draft (or the tool's dry-run equivalent if it has one); paste evidence into DECISIONS.md
4. `npm run build` and `npm run lint` clean; `cargo test` still green

## Handoff

Append a dated entry to docs/DECISIONS.md with Decisions / Deviations / Learnings / Impact on later WOs. If you changed a contract doc (tickler semantics, stage fields, tool registry), list the affected WOs.

## Open decisions

- Template format for point-mapped letters (a tiny mustache-style substitution vs structured blocks — record the choice).
- Follow-up cadence source (profile rubric key — record the key name).
- Whether the email tools get a shared module for IMAP/Gmail auth or stay separate (record the choice).
