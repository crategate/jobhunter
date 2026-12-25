# WO3: App Shell — One Lead On Screen
Status: Not started | Decided: 2026-12-24 (revised)

## Mission

A minimal cockpit shell: the current lead on screen, a strip showing the next one getting ready, and a reserved right side for the Brave window. No features. Features get decided one at a time in later sessions.

## Read first

1. `docs/DECISIONS.md` (WO2's entry — the API you consume)
2. WO2's engine code or its DECISIONS transcript
3. WO1's app skeleton

## Deliverables

- [ ] Zustand store that polls WO2's API (GET /now, GET /next on a short interval — no WS yet) and holds: current lead, next lead, connection status. Store mirrors the API only (D9: the app never stores state of its own).
- [ ] Layout: left column = the current lead (kind, url, payload summary — enough to identify it), plus a Done and a Skip button wired to the API; a thin "up next" strip; right side = a stage panel placeholder (a bordered box labeled for the Brave window, showing nothing yet). Split-window arrangement with the real Brave window happens at the OS level — the app just keeps its layout honest about it.
- [ ] Empty and disconnected states render without crashing.
- [ ] Dark, plain styling. No design system work, no component library.

## Constraints

- No editor. No per-kind views. No lint. No routing. Each of those is a feature session that gets decided then, with the boss, not by this doc.
- Anything the lead "needs" (a form review, a cover letter, an email) is out of scope here — this WO renders identity + done/skip only.

## Out of scope

Everything not listed in Deliverables. Especially: WebSocket, writing anything, talking to Brave or CDP, the scan.

## Verify

1. `npm run build` and `npm run lint` clean
2. Against a running engine: take a lead via curl, watch it appear in the app; click Done, watch it clear — paste what you saw into DECISIONS.md

## Handoff

Append a dated entry to docs/DECISIONS.md: the API shapes as consumed, and what the first feature session must know.
