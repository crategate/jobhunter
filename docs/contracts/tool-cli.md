# Tool CLI contract

Normative for the tools' stdin/stdout interface and purity rules. Binds
future tool ports and the engine's dispatch layer (both deferred — see
status below).

> Status 2026-12-25: no tool dispatch exists in the engine yet and the
> `tools/` skeleton has one placeholder module. The invocation shape, exit
> codes, result schema, and purity rules below are the standing contract for
> any tool written now. References to stations, lanes, and
> `ToolSucceeded`-event folding describe the dispatch layer feature sessions
> will build; until then `lead.station` should be read as the lead's current
> `state` from the foundation lead-model contract.

## 1. Invocation

```
python -m tools.<name> run
```

- `run` reads one JSON job spec from stdin (UTF-8, one document) and prints one JSON result to stdout.
- The engine sets the working directory to a scratch dir unique to the job. A tool may write only inside that scratch dir.
- The engine passes profile data inside the job spec. A tool never reads the profile dir itself.

## 2. Exit codes

| Exit | Meaning | Engine behavior (when dispatch lands) |
|------|---------|--------------------------------------|
| 0 | Success. Result JSON on stdout. | Record success; fold `station_result.facts` into `payload_json`. |
| 2 | Expected failure (posting closed, form shape unknown, missing field). Result JSON carries an `error` object. | Record expected failure; lead path per the tool's contract. |
| 1 | Crash (bug, unhandled exception). stdout may be partial; stderr has the traceback. | Treat as retryable. |

Any other exit code is treated as 1.

## 3. Job spec

Required fields:

| Field | Type | Rule |
|-------|------|------|
| `job_id` | string | Engine-generated idempotency key. Unique per job. |
| `profile_dir` | string | Path to the profile dir (D8 boundary). Read-only for the tool. |
| `cdp_endpoint` | string or null | WebSocket URL of the browser's CDP endpoint, e.g. `ws://127.0.0.1:9222`. Null when the job needs no browser. |
| `lead` | object | `{id, kind, state, url, payload_json}`. `payload_json` is a JSON object of lead-specific facts accumulated so far. |

Optional fields: `dry_run` (boolean, default false — act but do not commit
the guarded action), `scratch_dir` (string). Unknown fields must be ignored
by tools, so the engine may extend the spec later.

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
| `station_result` | object or null | Per-tool result object. Required when `ok` is true, null otherwise. |
| `error` | object or null | `{code, message, details?}`. Required when `ok` is false. `code` is a snake_case string stable per failure mode. `message` is human-readable. |

The engine stores the raw result JSON against the job and merges
`station_result.facts` into the lead's `payload_json`.

## 5. station_result conventions

Each tool owns its `station_result` shape. Shared conventions:

- snake_case keys.
- Include `summary`: one sentence a human can read in the dashboard stage panel.
- Facts meant for later processing go in a `facts` object.
- Never include secrets; redact anything that looks like a credential before printing.

## 6. Purity rules

1. No writes outside the scratch dir.
2. No writes to the engine's sqlite file, the profile dir, or the repo.
3. Network access only to `cdp_endpoint` and the lead's `url` (and hosts that URL redirects to).
4. No deciding: a tool reports facts and outcomes. State changes belong to the engine.
5. Guarded submit: a tool must not submit a form on an auto lead. The engine enforces this too; the tool double-checks and exits 2 with code `guard_violation` rather than submit.
6. `dry_run` true means: fill, never submit, and report what would have been submitted.
