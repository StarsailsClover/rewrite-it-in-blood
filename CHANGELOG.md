# Changelog

All notable changes to rewrite-it-in-blood are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to the BC version scheme (`v{Year}.{Major}-Alpha N`).

## [Unreleased]

### Fixed

- `riib-bot`: compose the PR body before applying the rewrite. The action used
  to call `body` after `apply`, so every opened PR reported "(nothing)" and
  "0 line(s) of documentation, rewritten"; the body step now also honours
  `all-md`.

### Changed

- `riib-bot`: end-to-end verified in GitHub Actions with the
  [`riib-bot-e2e-demo`](https://github.com/StarsailsClover/riib-bot-e2e-demo)
  fixture repository: PR #2 changed only `README.md` (2 lines), kept the
  fenced code block and `src/main.rs` untouched, and a re-run after merge
  reported "nothing to rewrite".

## [v27.0-Alpha.2] — 2027-01-01

### Added

- `hemoglobin/` — the first component that is genuinely written in **Blood**
  (0.0.30, pre-alpha): a real Blood package (`main.blood`, `package.blood`)
  that computes purity in tenths of a percent with integer-only rounding and
  renders the CLI report. Includes 7 VM tests, a `@derive(cli.Command)` entry
  and bilingual READMEs.
- `site/` — a single-file, self-contained static site (`index.html`) with the
  leaderboard, an interactive purity meter, the manifesto and tool links.
  `site/sync-data.py` keeps the inlined leaderboard JSON in sync with
  `blood-purity/leaderboard.json` (`--check` gate in `make test`).
- `.github/workflows/pages.yml` — deploys `site/` to GitHub Pages.

### Changed

- `Makefile`: added `blood` (check + lint + VM tests), `blood-build` and `site`
  targets; `make test` now also verifies the site data is in sync.
- `ci.yml`: new `blood` job that installs Blood 0.0.30, runs `blood check`,
  `blood lint`, `blood test --engine vm`, then builds a native binary with
  Clang and smoke-tests its output.
- Version bumped to `27.0.0-alpha.2` (`v27.0-Alpha.2`).
- Self-scan is no longer 0.0% Blood: the repository is now 7.0% Blood (90 lines
  in `hemoglobin/main.blood`).

### Documentation

- Added bilingual READMEs for `blood-purity/` (English and Chinese).
- Updated root READMEs, component tables, badges and verification records for
  `hemoglobin/` and `site/`.

### Notes

- Native `blood build` requires Clang 16+, which is not installed on the cloud
  VM; the package is verified locally through `blood check`, `blood lint` and
  `blood test --engine vm`, and natively in the `blood` CI job.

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
