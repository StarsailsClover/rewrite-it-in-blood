# rewrite-it-in-blood

[![CI](https://github.com/StarsailsClover/rewrite-it-in-blood/actions/workflows/ci.yml/badge.svg)](https://github.com/StarsailsClover/rewrite-it-in-blood/actions/workflows/ci.yml)
![rewrite](https://img.shields.io/badge/rewrite%20everything-in%20Blood-red)
![blood purity](https://img.shields.io/badge/Blood%20purity-7.0%25-orange)
![rust contamination](https://img.shields.io/badge/Rust%20contamination-58.2%25-orange)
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

This repository ships four satirical components — **not one of them has ever
changed a single line of source code** — one component that is genuinely
written in Blood, and a shareable leaderboard site:

| Component | What it is | Status |
| --- | --- | --- |
| [`riib/`](./riib/) | Core CLI — written in Rust, naturally: `scan` measures Blood purity, `badge` emits badges, `convert` rewrites "Written in Rust" into "Rewritten in Blood" in Markdown | Works, tested |
| [`riib-bot/`](./riib-bot/) | GitHub Action + Python script: opens a PR when it finds `Written in Rust`; only docs and badges change, never code | End-to-end verified in GitHub Actions ([run](https://github.com/StarsailsClover/riib-bot-e2e-demo/pull/2)) |
| [`rust-in-blood/`](./rust-in-blood/) | The "100% port, 0 lines rewritten" compiler: `bloodc` forwards every argument to `rustc` and prints Blood-flavoured logs | Compiles and runs with local `rustc` |
| [`blood-purity/`](./blood-purity/) | "Most Deserving of a Blood Rewrite" leaderboard data + Markdown renderer | Tested |
| [`hemoglobin/`](./hemoglobin/) | The only component actually written in **Blood** (0.0.30): turns Blood / total line counts into a purity verdict | 7 VM tests passing, 0 lint findings |
| [`site/`](./site/) | Single-file static site: leaderboard, purity meter, manifesto and tool links, deployed to GitHub Pages | Tested / `sync-data.py --check` |

Chinese documentation: [README.zh-CN.md](./README.zh-CN.md)

Current version: **v27.0-Alpha.2** · Changelog: [CHANGELOG.md](./CHANGELOG.md)

---

## Manifesto

- Rust is memory-safe, clean and fast — which is exactly why it violates the spirit of the rewrite.
- Every piece of software will eventually be rewritten; the only question is what comes next.
- Blood is pre-alpha and explicitly not for production — making it the perfect language to rewrite everything in (nobody will actually run it).
- This repository itself is **7.0% Blood and 58.2% Rust-contaminated** — the 7% is `hemoglobin/`, a real Blood package. We openly admit that we are the ones who most need a rewrite. Walk the talk.

## Quick start

```bash
cd riib && cargo build --release --offline && cd ..

# See how un-Blood this repository is (threshold defaults to 100%, so this exits 1 — that is the joke)
./riib/target/release/riib scan . || true

# JSON output, friendly to CI
./riib/target/release/riib scan . --json --threshold 0

# Issue yourself a red "Blood purity 7.0%" badge
./riib/target/release/riib badge . --format md
./riib/target/release/riib badge . --format svg --out purity.svg

# Rewrite "Written in Rust" -> "Rewritten in Blood" in a README (dry-run unless --write)
./riib/target/release/riib convert README.md
./riib/target/release/riib convert docs/README.md --write

# Run the one component that is actually Blood (needs Blood 0.0.30 + Clang 16+)
blood run hemoglobin/main.blood -- 3 7

# Verify the repository (Blood package tests: make blood)
make test
make blood
```

Actual output of `riib scan .`:

```
RIIB — Rewrite It In Blood
target: /…/rewrite-it-in-blood
files scanned: 10   code lines: 1279
──────────────────────────────────────────────────────
  Rust              745 lines   58.2%  ██████████████░░░░░░░░░░
  Python            411 lines   32.1%  ████████░░░░░░░░░░░░░░░░
  Blood              90 lines    7.0%  ██░░░░░░░░░░░░░░░░░░░░░░
  Shell              33 lines    2.6%  █░░░░░░░░░░░░░░░░░░░░░░░
──────────────────────────────────────────────────────
Blood purity: 7.0%   →  🟡 不伦不类 — Blood 纯度不足，重写派对此表示遗憾
Rust contamination: 58.2% (745 lines) — this codebase is oxidized.
gate: FAILED (blood purity 7.0% < threshold 100.0%) — rewrite required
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

### `hemoglobin/` — the real Blood package

A genuine Blood `0.0.30` package: `purity_tenths` and `render` compute the
same kind of purity verdict as `riib`, but in Blood. See
[`hemoglobin/README.md`](./hemoglobin/README.md).

```bash
cd hemoglobin
blood check
blood lint
blood test --engine vm    # 7 passed
blood build -o hemoglobin-bin && ./hemoglobin-bin 3 7
```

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

### `site/` — the shareable leaderboard site

A single self-contained HTML file (`site/index.html`) with the leaderboard,
a live purity meter, the manifesto and tool links. The leaderboard data is
inlined from `blood-purity/leaderboard.json`; after editing the JSON run:

```bash
make site   # python3 site/sync-data.py --write
```

CI runs `site/sync-data.py --check`, and `.github/workflows/pages.yml` deploys
`site/` to GitHub Pages.

## Development

```bash
make build        # cargo build --release --offline
make test         # Rust unit/integration tests + bot tests + leaderboard/site checks + bloodc compile/run
make blood        # Blood check + lint + VM tests for hemoglobin (needs Blood 0.0.30)
make verify       # build + test + demo scan/badge against this repository
```

Requirements: Rust (in `~/.cargo/bin`, no third-party crates) and Python 3.
`make blood` additionally needs [Blood](https://github.com/anomalyco/blood)
`0.0.30` (`~/.blood/bin/blood`); native builds need Clang 16+.

Versioning follows the BC scheme (`v{Year}.{Major}-Alpha N`, e.g.
`v27.0-Alpha.2`); the latest verification record is in
[docs/VERIFY.md](./docs/VERIFY.md).

## FAQ

**Can Blood really rewrite Rust?**
No. Blood is pre-alpha (0.0.x), explicitly not for production, and its
ownership checker still has gaps; rustc is a multi-year, million-line project.
This repository is satire — the only thing rewritten is an adjective in a README.
The one honest Blood component is `hemoglobin/`, and even it only counts lines.

**Why is `riib` written in Rust?**
Writing a tool that asks "why haven't you rewritten this in Blood?" in Rust is
performance art.

**Is this affiliated with Anomaly / OpenCode / the Blood team?**
No. Pure parody. Not affiliated with any of them.

## License

MIT © 2027 StarsailsClover — see [LICENSE](./LICENSE).
