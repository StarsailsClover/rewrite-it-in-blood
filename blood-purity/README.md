# blood-purity — the rewrite leaderboard

Data and renderer behind the **"Most Deserving of a Blood Rewrite"** leaderboard.

Part of [rewrite-it-in-blood](../README.md). Chinese docs: [README.zh-CN.md](./README.zh-CN.md)

| File | Purpose |
| --- | --- |
| [`leaderboard.json`](./leaderboard.json) | Ranked entries: rustc, Linux kernel, Windows, Firefox (Gecko), ripgrep, curl, SQLite; plus an honorable mention for the Blood compiler itself (already 100% Blood — but it used to be Rust) |
| [`leaderboard.md`](./leaderboard.md) | Generated Markdown (do not edit by hand) |
| [`render.py`](./render.py) | Render `leaderboard.json` into Markdown; `--check` verifies `leaderboard.md` is current |

## Usage

```bash
python3 render.py                     # print Markdown to stdout
python3 render.py --out leaderboard.md  # regenerate the committed leaderboard
python3 render.py --check             # fail if leaderboard.md is stale (used in CI)
```

Ranking rationale: fame ÷ lines of Blood code. The denominator is always 0,
so the ranking is essentially by fame — which is the joke.

<!-- Git Hub@ Starsa ils Clo ver -->
