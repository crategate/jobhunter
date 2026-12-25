#!/usr/bin/env bash
# WO2 smoke: run the engine on a temp db, exercise the six endpoints with curl.
# Usage: scripts/smoke.sh  (from repo root)
set -u
cd "$(dirname "$0")/.."

DB="$(mktemp -d /tmp/opencode/jh-smoke.XXXXXX)/smoke.db"
JH_DB_PATH="$DB" JH_PORT=8787 ./engine/target/debug/jh-engine &
PID=$!
trap 'kill $PID 2>/dev/null; wait $PID 2>/dev/null' EXIT

for _ in $(seq 1 50); do
    curl -sf http://127.0.0.1:8787/now >/dev/null 2>&1 && break
    sleep 0.1
done

b() { curl -s -w '\n  -> HTTP %{http_code}\n' "$@"; echo; }

echo '## POST /leads (intake two leads)'
b -X POST http://127.0.0.1:8787/leads -H 'Content-Type: application/json' \
    -d '{"url":"https://acme.example/jobs/senior-eng","kind":"FormFill","payload":{"title":"Senior Engineer"}}'
b -X POST http://127.0.0.1:8787/leads -H 'Content-Type: application/json' \
    -d '{"url":"https://globex.example/careers/apply","kind":"CoverLetter"}'

echo '## GET /next (oldest ready lead)'
b http://127.0.0.1:8787/next

ID1=$(curl -s http://127.0.0.1:8787/next | python3 -c 'import sys,json;print(json.load(sys.stdin)["lead"]["id"])')

echo "## POST /leads/$ID1/take"
b -X POST "http://127.0.0.1:8787/leads/$ID1/take"

echo '## GET /now'
b http://127.0.0.1:8787/now

echo '## WIP-1: take the second lead while one is in Now (expect 409 WipLimit)'
ID2=$(curl -s http://127.0.0.1:8787/next | python3 -c 'import sys,json;print(json.load(sys.stdin)["lead"]["id"])')
b -X POST "http://127.0.0.1:8787/leads/$ID2/take"

echo "## POST /leads/$ID1/done"
b -X POST "http://127.0.0.1:8787/leads/$ID1/done"

echo "## POST /leads/$ID2/skip (with reason)"
b -X POST "http://127.0.0.1:8787/leads/$ID2/skip" -H 'Content-Type: application/json' \
    -d '{"reason":"not a fit"}'

echo '## GET /now and /next after (expect null, null)'
b http://127.0.0.1:8787/now
b http://127.0.0.1:8787/next

echo '## Event history of lead 1'
python3 - "$DB" "$ID1" <<'EOF'
import sqlite3, sys
conn = sqlite3.connect(sys.argv[1])
for row in conn.execute(
    "SELECT seq, from_state, to_state, actor FROM events WHERE lead_id=? ORDER BY seq",
    (sys.argv[2],),
):
    print("  seq=%s %s -> %s by %s" % row)
EOF

# --- WO4: the history endpoints + WS /events (nine-endpoint surface) ---

echo '## GET /leads (history, all states)'
b http://127.0.0.1:8787/leads

echo '## GET /leads?state=Done,Skipped (filtered)'
b 'http://127.0.0.1:8787/leads?state=Done,Skipped'

echo "## GET /leads/$ID1/events (over HTTP)"
b "http://127.0.0.1:8787/leads/$ID1/events"

echo '## WS /events: a changed notice arrives after a mutation'
python3 - <<'EOF'
import json, threading, urllib.request
import websocket

got = []
ws = websocket.create_connection("ws://127.0.0.1:8787/events", timeout=5)

def mutate():
    req = urllib.request.Request(
        "http://127.0.0.1:8787/leads",
        data=json.dumps({"url": "https://initech.example/jobs/3", "kind": "Manual"}).encode(),
        headers={"Content-Type": "application/json"}, method="POST")
    urllib.request.urlopen(req)

t = threading.Thread(target=mutate)
t.start()
msg = json.loads(ws.recv())  # blocks until the broadcast lands
t.join()
ws.close()
print(f"  received over WS: {msg}  -> {'OK' if msg == {'type': 'changed'} else 'UNEXPECTED'}")
EOF
