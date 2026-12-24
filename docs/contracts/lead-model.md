# Lead model contract

Normative. Binds WO2 (state machine), WO3 (dispatch), WO5 (API), WO6 (views), WO8 (lanes).

Language-neutral: this doc names shapes and rules. Implementation work orders bind them to Rust, TypeScript, or Python types.

## 1. LeadKind

A lead is a tagged union on `kind`. The kind fixes the station chain and nothing else. The dashboard view is a pure function of `(kind, station)` (decision D5).

| Kind | Purpose |
|------|---------|
| `FormFill` | Web application form on a job posting. The main lane. |
| `EmailDraft` | Outbound application email drafted for a human to send and await. |
| `CoverLetter` | Cover letter attached or pasted into another submission. |
| `XOutreach` | Direct-message outreach. Manual-only; automation forbidden (D11 lane rule). |
| `Manual` | Anything the pipeline cannot model. Human tracks it by hand. |

Kinds are a closed registry. Adding a kind is a contract change.

## 2. Stations

A station is a node in a kind's chain. A lead occupies exactly one station at a time. The station set is the union over all kinds, plus three shared failure stations.

### 2.1 FormFill

`Intake → Classify → Extract → Prefill → HumanReview → GuardedSubmit → Confirm → Done`

| Station | Lane | Owner | Meaning |
|---------|------|-------|---------|
| `Intake` | machine | engine | Lead recorded; URL and payload pending verification. |
| `Classify` | machine | tool | Posting classified; dead-posting detection runs here. |
| `Extract` | machine | tool | Facts extracted from the posting into structured form fields. |
| `Prefill` | machine | tool | Form filled with profile and extracted facts. Dry run first. |
| `HumanReview` | human | human | WIP-1 station. Human reviews the prefilled form and approves or skips. |
| `GuardedSubmit` | machine | tool | Submit executed under guard rules (D10). Never on lane `auto`. |
| `Confirm` | machine | tool | Confirmation scraped before success is declared (D10). |
| `Done` | terminal | — | Submitted and confirmed. |

### 2.2 EmailDraft

`Intake → Research → Draft → HumanEdit → QueueSend → AwaitingReply → Done`

| Station | Lane | Owner | Meaning |
|---------|------|-------|---------|
| `Intake` | machine | engine | Lead recorded. |
| `Research` | machine | tool | Contact and company facts gathered. |
| `Draft` | machine | tool | Email draft written from profile and research. |
| `HumanEdit` | human | human | WIP-1 station. Human edits the draft prose. |
| `QueueSend` | human | human | WIP-1 station. Draft is in the human's outbox queue awaiting send. |
| `AwaitingReply` | waiting | engine | Sent. `follow_up_due` drives the aging tickler (§6). |
| `Done` | terminal | — | Reply received, or follow-up policy exhausted. |

`HumanEdit` and `QueueSend` are both human stations but a lead holds only one of them at a time, so WIP-1 holds per lead.

### 2.3 CoverLetter

`Intake → Points → Draft → HumanEdit → AttachOrCopy → Done`

| Station | Lane | Owner | Meaning |
|---------|------|-------|---------|
| `Intake` | machine | engine | Lead recorded. |
| `Points` | machine | tool | Resume-matching points selected for the letter. |
| `Draft` | machine | tool | Letter drafted from points. |
| `HumanEdit` | human | human | WIP-1 station. Human edits the letter prose. |
| `AttachOrCopy` | human | human | WIP-1 station. Human attaches or pastes the letter into the target. |
| `Done` | terminal | — | Delivered. |

### 2.4 XOutreach

`Intake → Reminder → Done`

| Station | Lane | Owner | Meaning |
|---------|------|-------|---------|
| `Intake` | machine | engine | Lead recorded. |
| `Reminder` | human | human | WIP-1 station. The only working station; automation forbidden. |
| `Done` | terminal | — | Handled. |

### 2.5 Manual

`Intake → InProgress → Done`

| Station | Lane | Owner | Meaning |
|---------|------|-------|---------|
| `Intake` | machine | engine | Lead recorded. |
| `InProgress` | human | human | WIP-1 station. Free-form human work. |
| `Done` | terminal | — | Handled. |

### 2.6 Shared stations (all kinds)

| Station | Meaning |
|---------|---------|
| `NeedsAgent` | A tool hit something it cannot handle. Parked here until an agent claims it through the API (D4). Not on any chain; any station may transition into it, and it may transition back to the originating station or to `Dead`. |
| `Dead` | Terminal. The posting is closed, the company is a dead end, or the lead is withdrawn. `reason` is required. |
| `Skipped` | Terminal. The human or agent declined it. `reason` is required. A skipped lead can be reopened only by a human, which moves it back to its kind's first station. |

## 3. Actors

Every transition and event names an actor. Closed enum:

| Actor | Writes |
|-------|--------|
| `engine` | Queue moves, dispatches, ticklers, timeout transitions. |
| `tool:<name>` | The Python tool named `<name>`, reporting its station result. |
| `agent:<id>` | An OpenCode agent holding a claim. `<id>` is the claim id. |
| `human` | The operator, through the app or the API. |

## 4. Legal transitions

Row = from-station, columns grouped by actor. A cell lists stations that actor may move the lead to. Blank means no transition. Every event carries the actor, so this table is the full legality rule: WO2 encodes it and rejects everything else.

Common rows first, then kind-specific rows.

### 4.1 Common

| From | engine | tool:* | agent:* | human |
|------|--------|--------|---------|-------|
| `NeedsAgent` | — | — | originating station, `Dead` | `Dead`, `Skipped`, originating station |
| `Dead` | — | — | — | kind's first station (reopen) |
| `Skipped` | — | — | — | kind's first station (reopen) |

`originating station` means the station the lead was in when it entered `NeedsAgent`; the engine records it in the entering event's payload.

### 4.2 FormFill

| From | engine | tool:* | agent:* | human |
|------|--------|--------|---------|-------|
| `Intake` | `Classify`, `Dead` | — | — | `Dead`, `Skipped` |
| `Classify` | `Extract`, `Dead` | `Extract`, `Dead`, `NeedsAgent` | — | `Dead`, `Skipped`, `NeedsAgent` |
| `Extract` | `Prefill`, `Dead` | `Prefill`, `Dead`, `NeedsAgent` | — | `Dead`, `Skipped`, `NeedsAgent` |
| `Prefill` | `HumanReview`, `Dead` | `HumanReview`, `Dead`, `NeedsAgent` | — | `Dead`, `Skipped`, `NeedsAgent` |
| `HumanReview` | — | — | — | `GuardedSubmit`, `Dead`, `Skipped`, `NeedsAgent` |
| `GuardedSubmit` | `Confirm`, `Dead` | `Confirm`, `Dead`, `NeedsAgent` | — | `Dead`, `Skipped`, `NeedsAgent` |
| `Confirm` | `Done`, `Dead` | `Done`, `NeedsAgent` | — | `Dead`, `Skipped`, `NeedsAgent` |
| `Done` | — | — | — | — |

### 4.3 EmailDraft

| From | engine | tool:* | agent:* | human |
|------|--------|--------|---------|-------|
| `Intake` | `Research`, `Dead` | — | — | `Dead`, `Skipped` |
| `Research` | `Draft`, `Dead` | `Draft`, `Dead`, `NeedsAgent` | — | `Dead`, `Skipped`, `NeedsAgent` |
| `Draft` | `HumanEdit`, `Dead` | `HumanEdit`, `Dead`, `NeedsAgent` | — | `Dead`, `Skipped`, `NeedsAgent` |
| `HumanEdit` | `QueueSend`, `Dead` | — | — | `QueueSend`, `Dead`, `Skipped`, `NeedsAgent` |
| `QueueSend` | — | — | — | `AwaitingReply`, `Dead`, `Skipped`, `NeedsAgent` |
| `AwaitingReply` | `Done`, `Dead` | — | — | `Done`, `Dead`, `Skipped`, `NeedsAgent` |
| `Done` | — | — | — | — |

### 4.4 CoverLetter

| From | engine | tool:* | agent:* | human |
|------|--------|--------|---------|-------|
| `Intake` | `Points`, `Dead` | — | — | `Dead`, `Skipped` |
| `Points` | `Draft`, `Dead` | `Draft`, `Dead`, `NeedsAgent` | — | `Dead`, `Skipped`, `NeedsAgent` |
| `Draft` | `HumanEdit`, `Dead` | `HumanEdit`, `Dead`, `NeedsAgent` | — | `Dead`, `Skipped`, `NeedsAgent` |
| `HumanEdit` | `AttachOrCopy`, `Dead` | — | — | `AttachOrCopy`, `Dead`, `Skipped`, `NeedsAgent` |
| `AttachOrCopy` | — | — | — | `Done`, `Dead`, `Skipped`, `NeedsAgent` |
| `Done` | — | — | — | — |

### 4.5 XOutreach

| From | engine | tool:* | agent:* | human |
|------|--------|--------|---------|-------|
| `Intake` | `Reminder`, `Dead` | — | — | `Dead`, `Skipped` |
| `Reminder` | — | — | — | `Done`, `Dead`, `Skipped`, `NeedsAgent` |
| `Done` | — | — | — | — |

No tool actor appears on XOutreach. That is the automation-forbidden rule encoded in the table.

### 4.6 Manual

| From | engine | tool:* | agent:* | human |
|------|--------|--------|---------|-------|
| `Intake` | `InProgress`, `Dead` | — | — | `Dead`, `Skipped` |
| `InProgress` | — | — | — | `Done`, `Dead`, `Skipped`, `NeedsAgent` |
| `Done` | — | — | — | — |

## 5. WIP-1 semantics

Decision D6. One human lead at a time.

1. Exactly one lead per kind may occupy a human station at any moment. Human stations are `HumanReview`, `HumanEdit`, `QueueSend`, `AttachOrCopy`, `Reminder`, and `InProgress`.
2. The lead a human is acting on is the `now` lead for its kind. The dashboard shows one `now` lead per kind.
3. The engine may advance machine stations of any number of other leads at any time. The machine lane runs ahead and pre-stages the next lead for each kind.
4. A human transition that would violate rule 1 is rejected with error code `WipLimit`.
5. Waiting and terminal stations hold no WIP slot. `AwaitingReply` leads wait outside the WIP limit.

## 6. Priority, follow_up_due, and aging ticklers

Decision D7.

1. Every lead carries `priority` (integer; higher is more urgent) and `follow_up_due` (RFC 3339 timestamp or null).
2. The queue sorts by `priority` descending, then `follow_up_due` ascending, then lead creation time ascending.
3. **Aging tickler rule:** a lead in `AwaitingReply` or any waiting station whose `follow_up_due` is in the past resurfaces at the top of the queue. Concretely: when `follow_up_due < now`, the engine bumps `priority` to at least the current maximum plus one and emits an `Aged` event.
4. The engine re-checks due times on a tick (interval decided in WO3; the rule here is normative, the interval is not).
5. Only `human` and `engine` actors may set `priority` and `follow_up_due`. Tools report facts; the engine decides.

## 7. State diagrams

One Mermaid state diagram per kind. Shared stations (`NeedsAgent`, `Dead`, `Skipped`) shown on each.

### 7.1 FormFill

```mermaid
stateDiagram-v2
    [*] --> Intake
    Intake --> Classify : engine
    Classify --> Extract : engine / tool
    Classify --> NeedsAgent : tool / human
    Extract --> Prefill : engine / tool
    Extract --> NeedsAgent : tool / human
    Prefill --> HumanReview : engine / tool
    Prefill --> NeedsAgent : tool / human
    HumanReview --> GuardedSubmit : human
    HumanReview --> Skipped : human
    HumanReview --> NeedsAgent : human
    GuardedSubmit --> Confirm : engine / tool
    GuardedSubmit --> NeedsAgent : tool / human
    Confirm --> Done : engine / tool
    Confirm --> NeedsAgent : tool / human
    NeedsAgent --> GuardedSubmit : agent / human
    NeedsAgent --> Dead : agent / human
    Dead --> [*]
    Skipped --> [*]
    Done --> [*]
```

### 7.2 EmailDraft

```mermaid
stateDiagram-v2
    [*] --> Intake
    Intake --> Research : engine
    Research --> Draft : engine / tool
    Research --> NeedsAgent : tool / human
    Draft --> HumanEdit : engine / tool
    Draft --> NeedsAgent : tool / human
    HumanEdit --> QueueSend : human
    HumanEdit --> Skipped : human
    HumanEdit --> NeedsAgent : human
    QueueSend --> AwaitingReply : human
    QueueSend --> Skipped : human
    AwaitingReply --> Done : engine / human
    AwaitingReply --> Dead : engine / human
    NeedsAgent --> Draft : agent / human
    NeedsAgent --> Dead : agent / human
    Dead --> [*]
    Skipped --> [*]
    Done --> [*]
```

### 7.3 CoverLetter

```mermaid
stateDiagram-v2
    [*] --> Intake
    Intake --> Points : engine
    Points --> Draft : engine / tool
    Points --> NeedsAgent : tool / human
    Draft --> HumanEdit : engine / tool
    Draft --> NeedsAgent : tool / human
    HumanEdit --> AttachOrCopy : human
    HumanEdit --> Skipped : human
    HumanEdit --> NeedsAgent : human
    AttachOrCopy --> Done : human
    AttachOrCopy --> Skipped : human
    AttachOrCopy --> NeedsAgent : human
    NeedsAgent --> Points : agent / human
    NeedsAgent --> Dead : agent / human
    Dead --> [*]
    Skipped --> [*]
    Done --> [*]
```

### 7.4 XOutreach

```mermaid
stateDiagram-v2
    [*] --> Intake
    Intake --> Reminder : engine
    Reminder --> Done : human
    Reminder --> Dead : human
    Reminder --> Skipped : human
    Reminder --> NeedsAgent : human
    NeedsAgent --> Reminder : human
    NeedsAgent --> Dead : agent / human
    Dead --> [*]
    Skipped --> [*]
    Done --> [*]
```

### 7.5 Manual

```mermaid
stateDiagram-v2
    [*] --> Intake
    Intake --> InProgress : engine
    InProgress --> Done : human
    InProgress --> Dead : human
    InProgress --> Skipped : human
    InProgress --> NeedsAgent : human
    NeedsAgent --> InProgress : agent / human
    NeedsAgent --> Dead : agent / human
    Dead --> [*]
    Skipped --> [*]
    Done --> [*]
```
