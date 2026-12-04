# Performance notes (2026-12-02)

Measured on the x86_64 build box, release build, Xvfb, with
`tests/bench/fake-pass-cli-bench.py` standing in for pass-cli: fake data only,
and every call sleeps 300 ms to model pass-cli's network round trip. Real
pass-cli latency depends on the account and connection and has **not** been
measured; phone numbers have not been measured either.

```sh
PPG_BENCH_ITEMS=2000 PPG_BENCH_LATENCY_MS=300 GTK_A11Y=none GDK_BACKEND=x11 \
  xvfb-run -a cargo test --release --locked --bin proton-pass-gtk bench_ -- --ignored --nocapture
# add PPG_BENCH_DEEP=1 for “Search item contents” on
```

## Causes found

1. **Search rebuilt the whole list on every keystroke.** `filter()` removed every
   `AdwActionRow` and created a new one per matching item. With 2,000 items one
   keystroke took 2.3 s on average (up to 3.3 s); with 5,000 items 6.2 s.
2. **The list created a widget per item.** Loading a vault built every row up
   front: about 1 s for 2,000 items and 2.6 s for 5,000 on top of pass-cli.
3. **Startup made an extra pass-cli call.** `info` ran before `vault list`, so
   three serialized calls (`info`, `vault list`, `item list`) came before the
   first item. `info` was only used to detect “signed out”, which `vault list`
   also does by failing.
4. **The background search index starved the user.** With “Search item
   contents” on, the index loader called `item view` for each item in a loop
   and always got the pass-cli queue back before a waiting user request. Opening
   an item could wait until the whole vault was indexed (over 60 s at 2,000
   items in the benchmark, which timed out).
5. **Re-opening an item called pass-cli again** every time.

Not causes: pass-cli itself starts in about 10 ms (signed out), and the code
never spawns one process per item for the list. Flatpak overhead was not
measured.

## Changes

- The item list is a `GtkListView` over a `GListStore` with a `GtkCustomFilter`.
  Only visible rows are widgets, and search just refilters the model.
- Startup calls `vault list` first and only calls `info` if that fails.
- pass-cli calls have two priorities. The search index runs in the background
  and waits whenever a user request is queued, so a click waits for at most one
  running background call.
- Opened item details are cached in memory and dropped on refresh, edit, lock and
  sign-out. The cache holds metadata only: hidden and TOTP values are never parsed
  into `Detail`.
- A spinner shows while a vault loads, and empty results show a status page.
- `PPG_DEBUG_TIMING=1` prints pass-cli command names (for example
  `item view`) with durations, plus UI milestones, to stderr. It never prints
  IDs, arguments or output.

## Results (2,000 items unless noted, 300 ms simulated latency)

| Measurement | Before (main 18f86c5) | After |
|---|---|---|
| Vault list shown | 734–769 ms | 400–413 ms |
| Items shown | 2,064–2,088 ms | 797–805 ms |
| Items shown, 5,000 items | 3,360 ms | 846 ms |
| Search, per keystroke incl. repaint (avg / max) | 2,299 / 3,310 ms | 17 / 24 ms |
| Search per keystroke, 5,000 items (avg / max) | 6,175 / 7,857 ms | 16 / 25 ms |
| Open item (first time) | ~350 ms | ~350 ms (one pass-cli call) |
| Re-open the same item | ~345 ms | 10 ms (cached) |
| Open item while “Search item contents” indexes | > 60 s (timed out) | 406–607 ms |

Search per keystroke after the change is about one frame at 60 Hz. GTK's
search entry also waits 150 ms after typing stops before filtering.

## Still slow by design

- “Search item contents” still runs one `item view` per item, because
  `item list --show-secrets` would put every password in one process output.
  It now runs behind user actions.
- Every pass-cli call is a network round trip. A persistent pass-cli process or
  an on-disk cache would help, but an on-disk cache would store vault metadata
  outside Proton's encryption, so it is not done.
