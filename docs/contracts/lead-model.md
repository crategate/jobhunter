# Lead model contract

Normative. Binds the engine's state machine and everything that reads it.

> Rewritten 2026-12-25 to match the implemented foundation (see DECISIONS
> entries for WO2 and the 2026-12-25 boss directives). The original
> per-kind station chains (Intake → Classify → Extract → …, five closed
> kinds, per-kind WIP-1, priority/follow_up_due, aging ticklers) live in the
> design doc and may be reintroduced by feature sessions. Nothing below
> forbids that growth; it just records what exists now.

## 1. States

The pipeline is a flat set of six states:

```
New → Preparing → Ready → Now → Done
                          ↘ Skipped
```

| State | Meaning |
|-------|---------|
| `New` | Lead recorded. Never observable — intake advances through it synchronously. |
| `Preparing` | Marker for future machine preparation (WO4 owns what this means). Never observable via the API today. |
| `Ready` | Waiting in the pipeline. `GET /next` returns the oldest `Ready` lead. |
| `Now` | The one lead the human is working. WIP-1: at most one lead in `Now`, globally. |
| `Done` | Terminal. Finished. |
| `Skipped` | Terminal. Declined, with optional reason recorded in history. |

## 2. Kind

`kind` is a free string on the lead, default `Unclassified`. The engine does
not branch on it. Classification of kinds (including the
needs-writing vs auto distinction WO4 needs) is intake's job and rides in
`payload_json` until a feature session promotes it.

## 3. Actors

Transitions recorded in the event log name an actor:

| Actor | Writes |
|-------|--------|
| `engine` | Intake advance (`New → Preparing → Ready`). |
| `human` | take / done / skip via the API. |

Tool and agent actors do not exist yet — tool dispatch and claims are
deferred to feature sessions.

## 4. Legal transitions

| From | To | Actor | Notes |
|------|----|-------|----|
| `New` | `Preparing` | engine | Synchronous with intake. |
| `Preparing` | `Ready` | engine | Synchronous with intake. |
| `Ready` | `Now` | human | Rejected with `WipLimit` while any lead is in `Now`. |
| `Now` | `Done` | human | |
| `Ready` | `Skipped` | human | Optional reason. |
| `Now` | `Skipped` | human | Optional reason. Frees the WIP slot. |

Everything else is rejected with `illegal_transition`.

## 5. WIP-1

One lead in `Now` at a time, globally (not per kind). Enforced at transition
time in `take`. Terminal states hold no slot.

## 6. Ordering

`GET /next` is oldest-first by `created_at`. Priority, `follow_up_due`, and
aging ticklers (original contract §6) are deferred to feature sessions.
