# Cockpit Architecture Design

**Status:** Decided 2026-12-24, minimized same day. This document records direction and big ideas only. Specific shapes in it — the five lead kinds, their station chains, the command enum — were first-pass scaffolding realized in WO1's contracts. They are provisional: simplify and revise them feature by feature, logging changes in docs/DECISIONS.md. If this doc and the code disagree, the code and DECISIONS.md win.

## 1. Intent & Why

The current job-hunt pipeline is a batch loop: agents fill applications in bulk, report back, Kev acts in a batch, reports back — with ambiguous ownership of each lead and heavy context-juggling.

The new model: **one lead at a time for the human**, while a machine lane prepares the next lead so it is ready the moment the human finishes the current one. This gives determinism, legibility for both operator and agents, and a clean portfolio piece.

## 2. Goals / Non-goals / Anti-goals

| Category | Scope |
|----------|-------|
| **Goals** | WIP-1 human loop with machine lane running ahead; engine-owned state; deterministic dispatch with agent escape hatch; writing happens only in the app |
| **Non-goals** | Multi-user; cloud deploy; replacing Python tools with Rust; onboarding for strangers |
| **Anti-goals** | Agent-driven browser as primary path; app holding state; PII in repo; rebuilding the batch loop with better styling |

## 3. Current State

The `~/Documents/jobhunt` stack contains ~12k lines of Python tools in `tools/`:

- **Port first:** `form_fill.py`, `form_snapshot.py`, `parse_check.py`, `candidate_facts.py` → profile
- **Defer:** `lanes.py`, `email_discovery.py`, `gmail_drafts.py` (until WO8), `variant/letter_batch` (until needed)

## 4. Architecture

```
┌──────────────────────┐          ┌──────────────────────┐
│  Brave Browser       │          │  TypeScript Web App  │
│  (right pane)        │          │  (left pane)         │
│                      │          │                      │
│  ┌────────────────┐  │          │  ┌──────────────┐    │
│  │ Stage Panel    │◄─┼──CDP─────┤  │ Zustand      │    │
│  │ (URL, action,  │  │          │  │ Store        │    │
│  │  status)       │  │          │  └──────┬───────┘    │
│  └───────┬────────┘  │          │         │            │
│          │           │          │  HTTP+WS│            │
└──────────┼───────────┘          └────┬────┘            │
           │ CDP                       │                 │
    ┌──────┴──────┐                    │                 │
    │ Python Tools│                    │                 │
    │ (actuators) │                    │                 │
    └──────┬──────┘                    │                 │
           │ stdin/stdout JSON         │                 │
    ┌──────┴──────┐                    │                 │
    │  jh-engine  │◄───────────────────┤                 │
    │  (Rust)     │                    │                 │
    └──────┬──────┘                    │                 │
           │                           │                 │
    ┌──────┴──────┐                    │                 │
    │  sqlite     │                    │                 │
    │  (events)   │                    │                 │
    └─────────────┘                    │                 │
                                       │                 │
                               ┌───────┴───────┐        │
                               │ OpenCode Agent│        │
                               │  (claims)     │        │
                               └───────────────┘        │
```

### Three Runtimes, One Job Each

| Runtime | Crate/Dir | Binary | Responsibility |
|---------|-----------|--------|----------------|
| Rust engine | `engine/` | `jh-engine` | State ownership, dispatch, tool spawning, HTTP+WS API, claims |
| Python tools | `tools/` | — | Actuators only; JSON stdin → JSON stdout; exit 0/1/2 |
| TS web app | `app/` | `vite` | Cockpit UI; store mirrors engine API; prose editor |

### Boundary Invariants

| Boundary | Rule |
|----------|------|
| Engine ↔ Browser | Engine never does browser work, never writes prose |
| Engine ↔ Tools | Tools never decide anything, never write state |
| App ↔ Engine | App never stores state; its store mirrors the API |
| Profile ↔ Repo | Profile data never enters the repo |

## 5. The Inversion

The core decision: **the engine dispatches**. Leads advance only via state transitions. The engine calls the deterministic tool for each station. When a station hits something tools cannot handle (weird portal, unknown ATS shape), the lead parks in `NeedsAgent` and an OpenCode agent CLAIMS it through the engine API, does the improvised part, and reports the outcome as a transition.

Agents are on the loop, not in the loop. Agentic browser improvisation should become rare.

## 6. Lead Model

Lead kinds as a tagged union. The dashboard view is a pure function of `(lead_kind, station)`.

| Kind | Station Chain |
|------|---------------|
| **FormFill** | Intake → Classify → Extract → Prefill → HumanReview → GuardedSubmit → Confirm → Done |
| **EmailDraft** | Intake → Research → Draft → HumanEdit → QueueSend → AwaitingReply → Done |
| **CoverLetter** | Intake → Points → Draft → HumanEdit → AttachOrCopy → Done |
| **XOutreach** | Intake → Reminder → Done |
| **Manual** | Intake → InProgress → Done |

Failure paths: `NeedsAgent`, `Dead` (posting closed), `Skipped`.

## 7. Storage & Event Envelope

Single SQLite file. Engine is the only writer. Event-sourced: append-only events table, projected leads table. Default path `./var/jobhunter.db` (gitignored), env override `JH_DB_PATH`.

### Events Table

| Field | Type | Notes |
|-------|------|-------|
| `event_id` | UUID | Primary key |
| `lead_id` | UUID | FK to leads |
| `seq` | INTEGER | Monotonic per lead |
| `at` | ISO8601 | Timestamp |
| `actor` | TEXT | `engine` \| `tool:<name>` \| `agent:<id>` \| `human` |
| `type` | TEXT | State transition or tool output |
| `payload` | JSON | Transition details or tool stdout |

### Leads Table

Projected from events. Contains current state, priority, `follow_up_due`, and derived fields.

### Jobs Table

Tracks dispatched tool runs: `job_id`, `lead_id`, `tool_name`, `status`, `started_at`, `finished_at`, `exit_code`, `stdout`, `stderr`.

## 8. The Operator Loop and the Machine Lane

- **Pull model:** the human pulls the next lead from the queue.
- **WIP-1:** one "now" lead per human station.
- **Pre-staging:** machine stations run ahead; the next lead is pre-staged and ready when the human finishes.
- **Aging ticklers:** stalled/waiting leads resurface via aging logic. `follow_up_due` drives priority bumps.

## 9. Right Pane

Brave launches with `--remote-debugging-port`. Engine/tools attach over CDP. The app's right-hand "stage" panel shows what the browser is doing: current URL, current action, status.

## 10. Profile Boundary & Privacy Rules

- Private config dir default `~/Documents/jobhunt/profile` (env `JH_PROFILE_DIR`).
- Holds `candidate-facts.yaml`, `rubric.md`, `strategy.md`.
- Engine injects profile data into tool dispatch.
- **Hard rule:** this repo never contains PII, resume content, or private jobhunt-book material.
- Intended to become open source later. Ships `profile.example/` with placeholders.

## 11. Standing Rules to Encode

| Rule | Where |
|------|-------|
| No em dashes, no colons, no semicolons in outbound prose | Editor lint |
| X lane manual-only (automation forbidden) | App view + engine dispatch |
| Guarded submit (never submits prose on lane 'auto') | `form_fill` port |
| Dead-posting detection regexes | `form_fill` port |
| Confirmation scraping before declaring success | `form_fill` port |

## 12. Approaches Considered

| Approach | Verdict | Rationale |
|----------|---------|-----------|
| App as engine | Rejected | Delays the fix; rewrites proven tools |
| Agents keep orchestrating, engine as ledger | Rejected | State stays advisory; batch ambiguity returns |
| Cockpit over Rust engine | **Chosen** | Deterministic dispatch, clear boundaries, fast loop |
| Files/markdown for storage | Rejected | The disease we are fixing |
| SQLite event log | **Chosen** | Engine-owned, queryable, event-sourced |

## 13. Sequencing

See `docs/work-orders/00-INDEX.md`.
