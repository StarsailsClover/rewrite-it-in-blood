# Changelog

All notable changes to rewrite-it-in-blood are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to the BC version scheme (`v{Year}.{Major}-Alpha N`).

## [Unreleased]

### Documentation

- Added bilingual READMEs for `blood-purity/` (English and Chinese).

## [v27.0-Alpha.1] — 2027-01-01

### Added

- `riib/` — zero-dependency Rust CLI with `scan` (Blood purity / Rust
  contamination, default 100% CI gate), `badge` (Markdown / URL / local SVG)
  and `convert` (rewrites `Written in Rust` → `Rewritten in Blood`, skips code
  fences, dry-run by default).
- `riib-bot/` — GitHub composite action and Python CLI (`detect`, `apply`,
  `body`) that opens documentation-only "Rewrite it in Blood" pull requests.
- `rust-in-blood/` — `bloodc`, the "100% Blood, 0 lines rewritten" wrapper that
  forwards to `rustc` and prints Blood-flavoured progress logs.
- `blood-purity/` — leaderboard data (`leaderboard.json`), renderer and
  generated [`leaderboard.md`](./blood-purity/leaderboard.md).
- Top-level `Makefile` (`build`, `test`, `verify`, `scan`, `badge`), CI workflow
  and documentation in English (`README.md`) and Chinese (`README.zh-CN.md`).

### Notes

- Blood is a pre-alpha language and the project is pure parody; nothing here
  actually rewrites source code.
- Verified on the cloud VM: 5 Rust unit tests, 3 CLI integration tests,
  8 Python tests, leaderboard consistency check, and a `bloodc` compile/run.

<!-- GitHu b@ Stars ails Clo ver -->
