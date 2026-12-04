#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Benchmark double for pass-cli. Never talks to Proton or reads a session.

Serves a large fake vault and sleeps PPG_BENCH_LATENCY_MS per call to model
pass-cli's network round trip. Appends one line per call (subcommand and
elapsed time only, no IDs or output) to PPG_BENCH_LOG when set.
"""
import json, os, sys, time

start = time.monotonic()
args = sys.argv[1:]
assert "--show-secrets" not in args
n = int(os.environ.get("PPG_BENCH_ITEMS", "2000"))
time.sleep(int(os.environ.get("PPG_BENCH_LATENCY_MS", "300")) / 1000)
WORDS = ["Mail", "Bank", "Shop", "Forum", "Cloud", "Router", "Work", "Game", "News", "Travel"]


def opt(name, default=""):
    return args[args.index(name) + 1] if name in args else default


def title(i):
    return f"{WORDS[i % len(WORDS)]} account {i:05d}"


out = ""
if args[:1] == ["info"]:
    out = json.dumps({"release_track": "stable", "id": "usr_bench", "email": "bench@example.invalid"})
elif args[:2] == ["vault", "list"]:
    out = json.dumps({"vaults": [{"name": f"Bench vault {v}", "vault_id": f"vlt_{v}", "share_id": f"shr_{v}"} for v in range(3)]})
elif args[:2] == ["item", "list"]:
    share = opt("--share-id")
    out = json.dumps({"items": [{
        "id": f"itm_{i:05d}", "share_id": share, "vault_id": "vlt_0", "state": "Active",
        "flags": [], "create_time": "2026-01-15T12:00:00", "modify_time": "2026-10-02T09:30:00",
        "title": title(i), "item_type": "alias" if i % 7 == 0 else "login"} for i in range(n)]})
elif args[:2] == ["item", "view"] and "--field" in args:
    out = "FAKE-bench-secret"
elif args[:2] == ["item", "view"]:
    i = int(opt("--item-id", "itm_0")[4:] or 0)
    out = json.dumps({"item": {
        "id": opt("--item-id"), "share_id": opt("--share-id"), "vault_id": "vlt_0",
        "content": {"title": title(i), "note": f"Bench note {i}", "item_uuid": "bench",
                    "content": {"Login": {"email": f"user{i}@example.invalid", "username": f"user{i}",
                                          "password": "FAKE-bench-password", "urls": [f"https://site{i}.example.invalid"],
                                          "totp_uri": "", "passkeys": [], "autofill_urls": []}},
                    "extra_fields": [], "platform_specific": None, "custom_icon": None},
        "state": "Active", "flags": [], "create_time": "2026-01-15T12:00:00", "modify_time": "2026-10-02T09:30:00"},
        "attachments": []})
elif args[:3] == ["item", "alias", "create"]:
    out = json.dumps({"id": "itm_alias_new", "alias": f"{opt('--prefix')}.bench42@passinbox.invalid"})
elif args[:3] == ["password", "generate", "passphrase"]:
    out = json.dumps({"password": "FAKE-Bench-Phrase"})
print(out)
log = os.environ.get("PPG_BENCH_LOG")
if log:
    with open(log, "a") as f:
        f.write(f"{' '.join(a for a in args[:2] if not a.startswith('-'))}\t{(time.monotonic() - start) * 1000:.0f}\n")
