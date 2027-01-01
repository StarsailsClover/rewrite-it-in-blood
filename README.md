# rewrite-it-in-blood

[![CI](https://github.com/StarsailsClover/rewrite-it-in-blood/actions/workflows/ci.yml/badge.svg)](https://github.com/StarsailsClover/rewrite-it-in-blood/actions/workflows/ci.yml)
![rewrite](https://img.shields.io/badge/rewrite%20everything-in%20Blood-red)
![blood purity](https://img.shields.io/badge/Blood%20purity-0.0%25-red)
![rust contamination](https://img.shields.io/badge/Rust%20contamination-100%25-orange)
![license](https://img.shields.io/badge/license-MIT-blue)

> **Rewrite It In Blood (RIIB)** — Rust was a phase. Every rewrite deserves a second rewrite.
>
> GitHub@StarsailsClover

A satire project aimed at people who rewrite everything in Rust (RIIR,
"Rewrite It In Rust"). If everything deserves a rewrite in Rust, then Rust
itself deserves a rewrite too — in **Blood**, the pre-alpha systems language
open-sourced by Anomaly (the team behind OpenCode) in December 2026. Blood's
self-hosting compiler started out in Rust and was later rewritten in Blood
("as though it had oxidized", as its author put it).

This repository ships four components, and **not one of them has ever changed
a single line of source code**:

| Component | What it is | Status |
| --- | --- | --- |
| [`riib/`](./riib/) | Core CLI — written in Rust, naturally: `scan` measures Blood purity, `badge` emits badges, `convert` rewrites "Written in Rust" into "Rewritten in Blood" in Markdown | Works, tested |
| [`riib-bot/`](./riib-bot/) | GitHub Action + Python script: opens a PR when it finds `Written in Rust`; only docs and badges change, never code | Locally verified (real PRs need `gh` in Actions) |
| [`rust-in-blood/`](./rust-in-blood/) | The "100% port, 0 lines rewritten" compiler: `bloodc` forwards every argument to `rustc` and prints Blood-flavoured logs | Compiles and runs with local `rustc` |
| [`blood-purity/`](./blood-purity/) | "Most Deserving of a Blood Rewrite" leaderboard data + Markdown renderer | Tested |

Chinese documentation: [README.zh-CN.md](./README.zh-CN.md)

Current version: **v27.0-Alpha.1** · Changelog: [CHANGELOG.md](./CHANGELOG.md)

---

## Manifesto

- Rust is memory-safe, clean and fast — which is exactly why it violates the spirit of the rewrite.
- Every piece of software will eventually be rewritten; the only question is what comes next.
- Blood is pre-alpha and explicitly not for production — making it the perfect language to rewrite everything in (nobody will actually run it).
- This repository itself is **0.0% Blood and 100% Rust-contaminated**. We openly admit that we are the ones who most need a rewrite. Walk the talk.

## Quick start

```bash
cd riib && cargo build --release --offline && cd ..

# See how un-Blood this repository is (threshold defaults to 100%, so this exits 1 — that is the joke)
./riib/target/release/riib scan . || true

# JSON output, friendly to CI
./riib/target/release/riib scan . --json --threshold 0

# Issue yourself a red "Blood purity 0.0%" badge
./riib/target/release/riib badge . --format md
./riib/target/release/riib badge . --format svg --out purity.svg

# Rewrite "Written in Rust" -> "Rewritten in Blood" in a README (dry-run unless --write)
./riib/target/release/riib convert README.md
./riib/target/release/riib convert docs/README.md --write

# Verify every component locally
make test
```

Actual output of `riib scan .`:

```
RIIB — Rewrite It In Blood
target: /…/rewrite-it-in-blood
files scanned: …   code lines: …
──────────────────────────────────────────────────────
  Rust          … lines   …%  ████████████████░░░░░░░░
  Python        … lines   …%  ██████░░░░░░░░░░░░░░░░░░
  Shell         … lines   …%  █░░░░░░░░░░░░░░░░░░░░░░░
──────────────────────────────────────────────────────
Blood purity: 0.0%   →  ❌ 完全未净化 — 不符合重写精神，建议整体重写为 Blood
Rust contamination: …% — this codebase is oxidized.
gate: FAILED (blood purity 0.0% < threshold 100.0%) — rewrite required
```

<!-- G itH ub @S tar sa ilsC lover -->

## Components

### `riib/` — core CLI (Rust, zero dependencies)

| Command | Purpose |
| --- | --- |
| `riib scan [PATH] [--threshold N] [--json]` | Count non-blank code lines per language, compute Blood purity and Rust contamination; exits 1 when purity is below the threshold (default 100) |
| `riib badge [PATH] [--format md\|url\|svg] [--out FILE]` | Emit a shields.io badge URL/Markdown or a local SVG badge |
| `riib convert [PATH...] [--write]` | Rewrite `Written in Rust` / `Built in Rust` and Rust badges in Markdown; skips code fences; dry-run by default |

Verdict tiers: `100%` ✅ pure Blood → `≥50%` 🟠 close to redemption → `>0%` 🟡 neither here nor there → `0%` ❌ completely un-purified.

### `riib-bot/` — the automated rewrite PR

A composite GitHub Action. `detect` → `apply` → `gh pr create`, with the PR title
`Rewrite it in Blood`. See [`riib-bot/README.md`](./riib-bot/README.md) for usage and permissions.

### `rust-in-blood/` — the "100% port" rustc driver

```bash
cd rust-in-blood && ./test.sh
```

It compiles `examples/hello.rs`, runs it, and prints `hello from Blood` — all
done by `rustc`, with zero Blood inside.

### `blood-purity/` — the leaderboard

Data lives in [`leaderboard.json`](./blood-purity/leaderboard.json), rendered
to [`leaderboard.md`](./blood-purity/leaderboard.md): rustc sits at #1 (the
ultimate boss of rewriting Rust), followed by the Linux kernel, Windows,
Firefox, ripgrep, curl and SQLite.

## Development

```bash
make build    # cargo build --release --offline
make test     # Rust unit/integration tests + bot tests + leaderboard check + bloodc compile/run
make verify   # build + test + demo scan/badge against this repository
```

Requirements: Rust (in `~/.cargo/bin`, no third-party crates) and Python 3.

Versioning follows the BC scheme (`v{Year}.{Major}-Alpha N`, e.g.
`v27.0-Alpha.1`); the latest verification record is in
[docs/VERIFY.md](./docs/VERIFY.md).

## FAQ

**Can Blood really rewrite Rust?**
No. Blood is pre-alpha (0.0.x), explicitly not for production, and its
ownership checker still has gaps; rustc is a multi-year, million-line project.
This repository is satire — the only thing rewritten is an adjective in a README.

**Why is `riib` written in Rust?**
Writing a tool that asks "why haven't you rewritten this in Blood?" in Rust is
performance art.

**Is this affiliated with Anomaly / OpenCode / the Blood team?**
No. Pure parody. Not affiliated with any of them.

## License

MIT © 2027 StarsailsClover — see [LICENSE](./LICENSE).
