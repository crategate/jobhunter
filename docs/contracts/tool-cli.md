# Tool CLI contract

Normative. Binds WO3 (dispatch and spawning), WO4 (tool ports).

Tools are Python actuators. They receive a JSON job spec on stdin and print a JSON result on stdout. They are pure: they decide nothing, write no state, and touch the network only through the CDP endpoint and the posting URL.

## 1. Invocation

```
python -m tools.<name> run
```

- `run` reads one JSON job spec from stdin (UTF-8, one document) and prints one JSON result to stdout.
- The engine sets the working directory to a scratch dir unique to the job. A tool may write only inside that scratch dir.
- The engine passes profile data inside the job spec. A tool never reads the profile dir itself.

## 2. Exit codes

| Exit | Meaning | Engine behavior |
|------|---------|-----------------|
| 0 | Success. Result JSON on stdout. | Append `ToolSucceeded`. |
| 2 | Expected failure (posting closed, form shape unknown, missing field). Result JSON on stdout carries an `error` object. | Append `ToolFailed`; station outcome per the tool's contract with the engine. |
| 1 | Crash (bug, unhandled exception). stdout may be partial; stderr has the traceback. | Append `ToolCrashed`; treat as retryable (WO3 policy). |

Any other exit code is treated as 1.

## 3. Job spec

Required fields:

| Field | Type | Rule |
|-------|------|------|
| `job_id` | string | Engine-generated idempotency key. Unique per job. A tool that retries internally must send the same `job_id` facts back. |
| `profile_dir` | string | Path to the profile dir (D8 boundary). Read-only for the tool. |
| `cdp_endpoint` | string or null | WebSocket URL of the browser's CDP endpoint, e.g. `ws://127.0.0.1:9222`. Null when the job needs no browser. |
| `lead` | object | `{id, kind, station, url, payload_json}`. `payload_json` is a JSON object of lead-specific facts accumulated so far (extracted fields, research notes, draft text). |

Optional fields:

| Field | Type | Rule |
|-------|------|------|
| `dry_run` | boolean | Default false. When true, the tool acts but does not commit the guarded action (§6). |
| `scratch_dir` | string | Where the tool may write. Set by the engine. |

Unknown fields must be ignored by tools, so the engine may extend the spec later.

## 4. Result schema

```json
{
  "ok": true,
  "station_result": {},
  "error": null
}
```

| Field | Type | Rule |
|-------|------|------|
| `ok` | boolean | True iff exit 0. |
| `station_result` | object | Per-tool result object (§5). Required when `ok` is true, null otherwise. |
| `error` | object or null | `{code, message, details}`. Required when `ok` is false, null otherwise. `code` is a snake_case string stable per failure mode. `message` is human-readable. `details` is an optional JSON object. |

The engine stores the raw result JSON against the job (`jobs.stdout`, design doc §7) and folds `station_result` into the lead's `payload_json` and the `ToolSucceeded` event.

## 5. station_result conventions

Each tool owns its `station_result` shape. Shared conventions:

- Use snake_case keys.
- Include `summary`: one sentence a human can read in the dashboard stage panel.
- Facts meant for later stations go in a `facts` object; the engine merges `facts` into `lead.payload_json`.
- Never include secrets. Redact anything that looks like a credential before printing.

## 6. Purity rules

1. No writes outside the scratch dir.
2. No writes to the engine's sqlite file, the profile dir, or the repo.
3. Network access only to `cdp_endpoint` and the lead's `url` (and hosts that URL redirects to).
4. No deciding: a tool reports facts and outcomes. Station choice belongs to the engine via the legal-transition table.
5. Guarded submit: a tool must not submit a form when the lead's lane is `auto`. The engine enforces this too; the tool double-checks and exits 2 with code `guard_violation` rather than submit.
6. `dry_run` true means: fill, never submit, and report what would have been submitted.

## 7. Worked example: form_fill Prefill dry run

The engine dispatches a Prefill job for a FormFill lead:

Job spec on stdin:

```json
{
  "job_id": "01JHFILL0EXAMPLE00000000000",
  "profile_dir": "/home/jane/Documents/jobhunt/profile",
  "cdp_endpoint": "ws://127.0.0.1:9222",
  "dry_run": true,
  "lead": {
    "id": "3f6f8f0e-1111-2222-3333-444455556666",
    "kind": "FormFill",
    "station": "Prefill",
    "url": "https://example-corp.example.net/careers/apply",
    "payload_json": {
      "job_title": "Staff Widget Engineer",
      "extracted": {"fields_seen": 14, "required_missing": []}
    }
  }
}
```

Result on stdout, exit 0:

```json
{
  "ok": true,
  "station_result": {
    "summary": "Filled 14 of 14 fields; nothing submitted (dry run).",
    "facts": {
      "fields_filled": 14,
      "fields_required_missing": [],
      "would_submit": true
    }
  },
  "error": null
}
```

The engine appends `ToolSucceeded` with this result, moves the lead to `HumanReview`, and the lead's `payload_json` gains the `facts` object.

Expected-failure example (exit 2), same job but the posting is closed:

```json
{
  "ok": false,
  "station_result": null,
  "error": {
    "code": "posting_closed",
    "message": "Posting returns 404; the job is no longer listed.",
    "details": {"http_status": 404}
  }
}
```
