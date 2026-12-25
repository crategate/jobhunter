# Event envelope contract

Normative. Binds the engine's event log and everything that reads history.

> Rewritten 2026-12-25 to match the implemented foundation (see DECISIONS
> entries for WO2 and the 2026-12-25 boss directives). The original envelope
> (UUID event ids, per-lead dense seq, closed type registry with
> ToolSucceeded/ClaimCreated/Aged/…) lives in the design doc and may be
> reintroduced by feature sessions.

## 1. Storage

History is an append-only `events` table. Every transition writes one event
row and updates the projected `leads` row in the same transaction.

Row shape, served verbatim by `GET /leads/{id}/events`:

| Field | Type | Rule |
|-------|------|------|
| `seq` | integer | Global AUTOINCREMENT across all leads (not per-lead). Monotonic in commit order. |
| `lead_id` | UUID string | The lead this event belongs to. |
| `from_state` | state or null | `null` for the first event of a lead. |
| `to_state` | state | The state after the transition. |
| `actor` | string | `engine` or `human` (see lead-model contract §3). |
| `at` | RFC 3339 timestamp with offset | Wall-clock commit time. |
| `note` | string or null | Free text; the only way annotations ride along (there is no separate note command). |

## 2. Guarantees

1. A lead's events, ordered by `seq`, reproduce its full state path — from
   `New` to its current state.
2. `seq` is globally monotonic, so cross-lead order in the table is commit
   order. Consumers may not depend on cross-lead semantics, only on ordering.
3. The engine is the only writer (D3).

## 3. WS stream

`WS /events` broadcasts bare change notices (`{"type":"changed"}`) after
every mutation — not event envelopes. See api.md §3.9. Serving full envelopes
over the socket, with replay from a client-supplied seq, is a
feature-session decision.
