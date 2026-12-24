# WO6: Web App Skeleton
Status: Not started | Decided: 2026-12-24

## Mission

A building, opinionated TypeScript skeleton whose Zustand store mirrors the engine API exactly — no business logic, no local state of consequence. This is the canvas WO7 and WO8 paint on: layout shell, type layer, API client, and the stage panel, all wired to the contract rather than to a running engine.

## Read first

1. `docs/contracts/api.md` — the surface you consume (the /snapshot shape may still be marked provisional; code against it and flag drift in DECISIONS.md)
2. `docs/contracts/lead-model.md` — kind/station pairs drive the view router
3. `docs/contracts/event-envelope.md`

## Skills to load

- typescript-best-practices — `/home/kev/dev/bookshelf/skills/typescript-best-practices/SKILL.md`
- vercel-react-best-practices — (harness skill)
- principle-exhaust-the-design-space — `/home/kev/dev/bookshelf/skills/principle-exhaust-the-design-space/SKILL.md`
- impeccable — (harness skill)

## Deliverables

- [ ] `app/src/api/` — typed client for every endpoint in api.md (snapshot, lead detail, commands) plus a WS hook: connect, replay from last-seen seq, live updates, exponential-backoff reconnect with jitter. Contract drift (unexpected fields, shape change) fails loudly at fetch time with a typed error naming the endpoint.
- [ ] `app/src/store/` — Zustand store holding: snapshot cache, current now-lead selection, last-event seq, connection status. ALL state arrives from the engine; the store has no setters that mutate domain state outside API responses and WS events.
- [ ] `app/src/views/` — one placeholder component per lead kind (FormFill, EmailDraft, CoverLetter, XOutreach, Manual), selected by the (kind, station) view router. Placeholders render the kind name, station name, and lead id — enough to prove routing.
- [ ] `app/src/components/` — shared atoms: StatusDot, Badge, Panel, KeyCap. Small, styled once, no prop proliferation.
- [ ] `app/src/stage/` — right-pane stage panel component: current browser URL, current action, status dot, dry-run vs live indicator. Data source: the stage fields of /snapshot (if the shape is provisional, isolate the mapping in one module so WO5's final shape changes one file).
- [ ] Layout shell: single-screen split — left main column renders the view for the current (kind, station) from the store; right stage panel always visible. NO client-side router: the view is a pure function of (kind, station).
- [ ] Types hand-written to match docs/contracts/api.md, parsed and validated at the API boundary with zod; domain types flow inward from the boundary, never the reverse.
- [ ] Visual direction: dark, dense, keyboard-first. Plain CSS (no Tailwind, no component library — dependencies are a liability for a solo-maintained repo); a single tokens.css for color/spacing tokens. Record the choice in DECISIONS.md.
- [ ] Vite dev proxy so `npm run dev` talks to 127.0.0.1:8787 with no CORS friction and no env vars.
- [ ] A vitest store test: a synthetic WS event updates the snapshot cache and bumps last-event seq.

## Constraints

- The store never holds state the engine API does not expose — this is the app's whole reason to exist; violating it recreates the CSV-soup disease with better styling.
- No client-side routing, no URL state, no persistence (no localStorage of domain data).
- One editor placeholder at most; the real editor is WO8.

## Out of scope

Real views beyond placeholders (WO7/WO8); the writing editor (WO8); e2e tests (WO7 ships the first Playwright suite); engine or tool work of any kind; mobile/responsive layout.

## Verify

1. `npm run build` — clean exit
2. `npm run lint` — eslint + prettier pass
3. `npx vitest run` — store test green
4. `npm run dev` boots and the layout renders the Manual placeholder against an empty/missing engine without crashing (connection status shows disconnected)

## Handoff

Append a dated entry to docs/DECISIONS.md with Decisions / Deviations / Learnings / Impact on later WOs. If you changed a contract doc (stage fields, snapshot shape), list the affected WOs.

## Open decisions

- zod vs a lighter typed-decoder library — record the choice and why.
- Stage panel mapping module name and the exact fields it reads — record them so WO5 and WO7 stay aligned.
