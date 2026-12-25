#!/usr/bin/env python3
"""WO4 scan intake: read the daily scan report and POST its leads to the engine.

Coupling (documented in docs/DECISIONS.md, WO4 entry): the scan's human-facing
daily report at <leads-dir>/<YYYY-MM-DD>.md. Two markdown tables are intaken:

  "## Top form and auto leads": | Company | Role | Location | Lane hint | Link |
    lane hint "auto"      -> payload.classification = "auto"  (flows straight to Done)
    lane hint "form-fill" -> payload.classification = "human" (waits in Ready)
  "## Email leads": | Company | Role | Recipient | Posting |
    -> kind EmailDraft, classification "human" (boss decision: human lane)

Idempotent: matches on url against GET /leads, so re-running never duplicates.

Usage:
  python3 scripts/intake-scan.py [--date YYYY-MM-DD] [--engine URL]
                                 [--leads-dir PATH] [--dry-run]

Defaults: newest <date>.md in the leads dir, engine http://127.0.0.1:8787,
leads dir ~/Documents/jobhunt/leads (env JH_LEADS_DIR overrides).
"""

import argparse
import json
import os
import re
import sys
import urllib.request

TABLE_RE = re.compile(r"^\|(.+)\|\s*$")
DATE_RE = re.compile(r"^(\d{4}-\d{2}-\d{2})\.md$")


def newest_report(leads_dir):
    candidates = [
        (f, m.group(1))
        for f in os.listdir(leads_dir)
        if (m := DATE_RE.match(f))
    ]
    if not candidates:
        sys.exit(f"no daily report (<YYYY-MM-DD>.md) found in {leads_dir}")
    return max(candidates)  # (filename, date) — ISO dates sort lexically


def parse_tables(path):
    """Return (form_auto_rows, email_rows) as raw cell lists."""
    with open(path, encoding="utf-8") as f:
        lines = f.readlines()

    def table_under(heading):
        rows, in_table, seen_separator = [], False, False
        for line in lines:
            if line.startswith("## "):
                if in_table:
                    break
                in_table = heading in line
                continue
            if not in_table:
                continue
            m = TABLE_RE.match(line.strip())
            if not m:
                continue
            cells = [c.strip() for c in m.group(1).split("|")]
            if set("".join(cells)) <= set("-: "):  # markdown separator row
                seen_separator = True
                continue
            if seen_separator and not cells[0].startswith("Company"):
                rows.append(cells)
        return rows

    form_auto = table_under("Top form and auto leads")
    email = table_under("Email leads")
    return form_auto, email


def to_leads(form_auto_rows, email_rows, date):
    leads = []
    for company, role, location, lane, link in form_auto_rows:
        if not link.startswith("http"):
            continue
        if lane not in ("auto", "form-fill"):
            print(f"  ! unknown lane hint {lane!r} for {company}, skipping", file=sys.stderr)
            continue
        leads.append({
            "url": link,
            "kind": "FormFill",
            "payload": {
                "company": company,
                "role": role,
                "location": location,
                "lane": lane,
                "classification": "auto" if lane == "auto" else "human",
                "source_date": date,
            },
        })
    for company, role, recipient, posting in email_rows:
        if not posting.startswith("http"):
            continue
        leads.append({
            "url": posting,
            "kind": "EmailDraft",
            "payload": {
                "company": company,
                "role": role,
                "recipient": recipient,
                "lane": "email",
                "classification": "human",
                "source_date": date,
            },
        })
    return leads


def http_json(url, method="GET", body=None):
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(url, data=data, method=method)
    req.add_header("Content-Type", "application/json")
    with urllib.request.urlopen(req) as resp:
        return json.load(resp)


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--date", help="report date; default newest <date>.md")
    ap.add_argument("--engine", default="http://127.0.0.1:8787")
    ap.add_argument("--leads-dir",
                    default=os.environ.get("JH_LEADS_DIR",
                                           os.path.expanduser("~/Documents/jobhunt/leads")))
    ap.add_argument("--dry-run", action="store_true",
                    help="parse and report only; no POSTs")
    args = ap.parse_args()

    if args.date:
        name, date = f"{args.date}.md", args.date
        path = os.path.join(args.leads_dir, name)
        if not os.path.exists(path):
            sys.exit(f"report not found: {path}")
    else:
        name, date = newest_report(args.leads_dir)
        path = os.path.join(args.leads_dir, name)

    form_auto_rows, email_rows = parse_tables(path)
    leads = to_leads(form_auto_rows, email_rows, date)
    print(f"report: {path}")
    print(f"parsed: {len(form_auto_rows)} form/auto rows, {len(email_rows)} email rows"
          f" -> {len(leads)} leads")

    if args.dry_run:
        for lead in leads:
            print(f"  [{lead['payload']['classification']}] {lead['kind']}"
                  f" {lead['payload']['company']}: {lead['url']}")
        return

    existing = {l["url"] for l in http_json(f"{args.engine}/leads")["leads"]}
    created = skipped = 0
    for lead in leads:
        if lead["url"] in existing:
            skipped += 1
            continue
        resp = http_json(f"{args.engine}/leads", method="POST", body=lead)
        state = resp["state"]
        print(f"  + {lead['payload']['company']} [{lead['payload']['classification']}]"
              f" -> {state} ({resp['id'][:8]}...)")
        existing.add(lead["url"])
        created += 1
    print(f"done: {created} created, {skipped} already existed (url match)")


if __name__ == "__main__":
    main()
