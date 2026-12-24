# Event envelope contract

Normative. Binds WO2 (event store), WO3 (dispatch and emission), WO5 (WS stream), WO6 (client store).

## 1. Envelope

Every fact the system records is one event with these fields:

| Field | Type | Rule |
|-------|------|------|
| `event_id` | UUID v4 | Primary key. Unique across all leads. |
| `lead_id` | UUID v4 | The lead this event belongs to. |
| `seq` | integer ≥ 0 | Monotonic per lead, dense from 0. First event of a lead has `seq` 0; each later event is previous plus 1. |
| `at` | RFC 3339 timestamp with offset | Wall-clock time the event was committed. |
| `actor` | enum | `engine`, `tool:<name>`, `agent:<id>`, or `human`. Same actor grammar as the lead model contract. |
| `type` | snake_case string | From the closed registry in §3. |
| `payload` | JSON object | Per-type schema in §3. Never null; use `{}` when a type carries no data. |

No other top-level fields. Extensions go inside `payload` per type.

## 2. Ordering and projection

1. Events are totally ordered per lead by `seq`. This is the guarantee consumers rely on.
2. Global order by `(at, event_id)` is best-effort. The engine commits events in commit order, but consumers must not depend on cross-lead ordering.
3. **Projection rule:** the leads table is a projection. For every lead, folding that lead's events from `seq` 0 in order must reproduce the lead's current state exactly: kind, station, priority, `follow_up_due`, and derived fields. WO2 proves this with a test that folds a lead's events and diffs against the projected row.
4. The engine is the only writer of events. Tools, agents, and the app propose transitions; the engine validates and appends.

## 3. Event type registry

Closed registry. Adding a type is a contract change.

| Type | Actor | Payload schema | Meaning |
|------|-------|----------------|---------|
| `LeadCreated` | `engine` | `{kind, url, priority?, source?}` | Lead recorded. First event, `seq` 0. |
| `Transitioned` | any | `{from, to, notes?}` | Station changed from `from` to `to`. `from` must equal the lead's current station; `to` must be legal per the transition table in the lead model contract. `notes` is free text for humans; it is the only way annotations ride along (see open decision in WO1: there is no separate note command). |
| `ToolDispatched` | `engine` | `{job_id, tool, station, job_spec_ref}` | A tool run was dispatched for this lead. `job_id` is the idempotency key (see the tool CLI contract). |
| `ToolSucceeded` | `tool:<name>` | `{job_id, exit_code, station_result}` | Tool exited 0. `station_result` is the tool's result object. |
| `ToolFailed` | `tool:<name>` | `{job_id, exit_code, error}` | Tool exited 2 (expected failure). `error` follows the tool CLI error schema. |
| `ToolCrashed` | `tool:<name>` | `{job_id, exit_code, stderr_tail}` | Tool exited 1. Engine treats as retryable (WO3 defines retry policy). |
| `NeedsAgentRaised` | `engine` | `{from, reason}` | Lead parked in `NeedsAgent`. `from` is the originating station (lead model contract §4.1). |
| `ClaimCreated` | `agent:<id>` | `{claim_id, why}` | An agent opened a claim on this lead. |
| `ClaimResolved` | `agent:<id>` | `{claim_id, outcome, notes?}` | Claim closed; `outcome` is `resolved` or `abandoned`. |
| `Aged` | `engine` | `{follow_up_due, priority_before, priority_after}` | Aging tickler fired (lead model contract §6). |
| `CommandRejected` | `engine` | `{command, code, message}` | A proposed transition or command failed validation. Recorded for legibility; it changes no state. |
| `PrioritySet` | `human` or `engine` | `{priority, reason?}` | Priority changed outside normal flow. |

Field rules:

- `from` and `to` in `Transitioned` use the station names from the lead model contract.
- All payload objects may carry extra diagnostic keys only when prefixed `x_`. Unprefixed keys are reserved.
- `Tool*` payloads always carry `job_id` so a lead's history links to the jobs table.

## 4. WS stream mapping

WO5 serves these events on `WS /events` verbatim, in commit order, with replay from a client-supplied `seq` on connect. The envelope on the wire is exactly the envelope in §1, serialized as JSON.
