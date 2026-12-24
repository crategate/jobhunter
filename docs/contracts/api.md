# API contract

Normative. Binds WO5 (server), WO6 (client store).

The engine serves this API on `127.0.0.1:8787`, HTTP/1.1 plus WebSocket. Localhost only; no auth in v1.

Shapes marked **provisional** are expected to change in the named work order. Everything else is fixed.

## 1. Conventions

1. All bodies are JSON. All timestamps are RFC 3339 with offset.
2. Error bodies are `{error: {code, message}}` only. Never stack traces, never internals. `code` is a stable snake_case string; `message` is safe to show a human.
3. IDs are UUID strings.
4. Actor attribution: mutating requests may carry a header `X-Actor: human` (default) or `X-Actor: agent:<id>`. The engine validates the actor against the legal-transition table before appending events.

## 2. Endpoints

### 2.1 GET /snapshot

The whole dashboard state in one response.

```json
{
  "now": {"FormFill": "<lead or null>", "EmailDraft": null, "CoverLetter": null, "XOutreach": null, "Manual": null},
  "queue": {
    "FormFill": {"Prefill": ["<lead>"], "HumanReview": []},
    "EmailDraft": {"Research": ["<lead>"]},
    "CoverLetter": {},
    "XOutreach": {},
    "Manual": {}
  },
  "stage": {"url": "https://example-corp.example.net/careers/apply", "action": "form_fill: filling", "status": "running"}
}
```

Rules:

- `now` holds at most one lead per kind: the lead currently occupying that kind's human station (lead model contract §5). Null when none.
- `queue` groups leads by kind, then by station, excluding leads in `now`. Each group is ordered by queue sort (priority desc, `follow_up_due` asc, creation asc). Empty kinds and stations may be omitted or empty; both are valid.
- `stage` is the right-pane stage panel: what the browser is doing. Fields are nullable strings. Sourced from the active tool job, so it is null when no job runs.
- **Shape provisional until WO5.** Open question recorded for WO5: flat (`queue.FormFill.Prefill`) vs nested (`queue.groups[].leads`). Default if undecided: the flat shape above.

### 2.2 GET /leads/:id

One lead with its full event history.

```json
{
  "lead": {
    "id": "<uuid>",
    "kind": "FormFill",
    "station": "HumanReview",
    "url": "https://example-corp.example.net/careers/apply",
    "priority": 5,
    "follow_up_due": null,
    "payload_json": {},
    "created_at": "2026-12-24T10:00:00Z",
    "updated_at": "2026-12-24T10:04:12Z"
  },
  "events": [{"event_id": "<uuid>", "lead_id": "<uuid>", "seq": 0, "at": "2026-12-24T10:00:00Z", "actor": "engine", "type": "LeadCreated", "payload": {}}]
}
```

`events` is ordered by `seq` ascending and carries the full envelope from the event-envelope contract.

### 2.3 POST /leads/:id/commands

Propose a human or agent command. The engine validates it against the legal-transition table, appends a `Transitioned` (or rejected) event, and returns the updated lead.

Command enum:

| Command | Body | Target station | Validation |
|---------|------|----------------|------------|
| `Approve` | `{command: "Approve", notes?: string}` | The legal next station for the lead's current station per the lead model contract, when exactly one non-terminal target exists for actor `human`. Rejected with `code: ambiguous_command` otherwise. | `notes` ≤ 2000 chars. |
| `Skip` | `{command: "Skip", reason: string}` | `Skipped` | `reason` required, 1-500 chars. |
| `Submit` | `{command: "Submit"}` | The kind's submit station (`GuardedSubmit`, `QueueSend`, `AttachOrCopy`, `Reminder`, `Done`) or the legal next human station, per the transition table. Rejected with `code: illegal_transition` when no legal target exists. | Lead must be in a human station. |
| `MarkDead` | `{command: "MarkDead", reason: string}` | `Dead` | `reason` required, 1-500 chars. |
| `RequestAgent` | `{command: "RequestAgent", why: string}` | `NeedsAgent` | `why` required, 1-1000 chars. Any station except `NeedsAgent`, `Dead`, `Skipped`, and terminal stations. |

Response: the updated lead, same shape as `GET /leads/:id` without `events`. Status 200 on acceptance; 409 with `{error: {code, message}}` on rejection (`illegal_transition`, `WipLimit`, `ambiguous_command`, `validation_error`). Unknown command: 400 `unknown_command`.

There is no generic note command. Notes ride on transitions as payload fields (event-envelope contract §3, `Transitioned`).

### 2.4 WS /events

Streams new events in commit order. On connect the client may send `{"from_seq": <int>, "lead_id": "<uuid>"}` to replay events for one lead from that `seq` (exclusive); then live events follow. Without the message, only live events stream. Wire format is the event envelope from the event-envelope contract, verbatim.

### 2.5 POST /claims and POST /claims/:id/resolve

The agent claims surface (D4). **Shape provisional until WO9.** Fixed points:

- `POST /claims` creates a claim: `{lead_id, why}`. Rejected with 409 `already_claimed` when the lead is already claimed.
- `POST /claims/:id/resolve` closes it: `{outcome: "resolved" | "abandoned", transition?, notes?}`. A resolution that moves the lead appends a `Transitioned` event with actor `agent:<id>`.
- Claims gate station changes by `agent:<id>` actors exactly as the transition table allows.

## 3. Error codes

| Code | HTTP | Meaning |
|------|------|---------|
| `unknown_command` | 400 | Command not in the enum. |
| `validation_error` | 400 | Body failed payload validation; `message` names the field. |
| `lead_not_found` | 404 | Unknown lead id. |
| `illegal_transition` | 409 | Transition not in the legal table for this actor and station. |
| `WipLimit` | 409 | WIP-1 rule (lead model contract §5) would be violated. |
| `ambiguous_command` | 409 | `Approve` or `Submit` has more than one legal target. |
| `already_claimed` | 409 | Lead already holds an open claim. |
