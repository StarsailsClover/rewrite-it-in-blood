# riib — Rewrite It In Blood CLI

[![CI](https://github.com/StarsailsClover/rewrite-it-in-blood/actions/workflows/ci.yml/badge.svg)](https://github.com/StarsailsClover/rewrite-it-in-blood/actions/workflows/ci.yml)

Zero-dependency Rust CLI that measures **Blood purity** and **Rust contamination**
of a codebase, emits "Blood purity" badges, and rewrites "Written in Rust" into
"Rewritten in Blood" in Markdown.

Part of [rewrite-it-in-blood](../README.md). Chinese docs: [README.zh-CN.md](./README.zh-CN.md)

```bash
cargo build --release --offline
./target/release/riib scan .            # default threshold 100%: non-Blood repos exit 1
./target/release/riib scan . --json --threshold 0
./target/release/riib badge . --format md
./target/release/riib badge . --format svg --out purity.svg
./target/release/riib convert README.md           # dry-run
./target/release/riib convert README.md --write   # apply
```

| Command | Purpose |
| --- | --- |
| `scan [PATH] [--threshold N] [--json]` | Count non-blank code lines per language; compute Blood purity and Rust contamination; exit 1 below threshold (default 100) |
| `badge [PATH] [--format md\|url\|svg] [--out FILE]` | shields.io badge or local SVG |
| `convert [PATH...] [--write]` | Rewrite `Written in Rust` / `Built in Rust` and Rust badges in Markdown; skips fenced code blocks; dry-run unless `--write` |

Verdict tiers: `100%` pure Blood · `≥50%` close to redemption · `>0%` neither
here nor there · `0%` completely un-purified.

Tests: `cargo test --offline` (5 unit + 3 CLI integration tests).

<!-- Git Hub@S tarsai lsC lover -->
