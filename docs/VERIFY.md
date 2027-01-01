# Verification Record (cloud VM)

- Date: 2027-01-01
- Environment: Linux (cloud host `vm`), rustc / cargo 1.100.1, Python 3.12.11
- Command: `make verify` (= `make build` + `make test` + demo self-scan)
- Version: v27.0-Alpha.1

## Results

| Component | Check | Result |
| --- | --- | --- |
| `riib` | 5 unit tests | ✅ 5 passed |
| `riib` | 3 integration tests (scan threshold gate, badge, convert dry-run / write / code-fence skip) | ✅ 3 passed |
| `riib-bot` | 8 unittest cases (line rewrite, badges, code fences, detect→apply→detect, PR body) | ✅ 8 passed |
| `blood-purity` | `render.py --check` matches `leaderboard.md` | ✅ OK |
| `rust-in-blood` | `bloodc` compiles `examples/hello.rs` and runs it | ✅ prints `hello from Blood` |

## Self-scan output (actual)

```
RIIB — Rewrite It In Blood
target: /home/user/Doubao/chats/38463184035209730/rewrite-it-in-blood
files scanned: 7   code lines: 1136
──────────────────────────────────────────────────────
  Rust              745 lines   65.6%  ████████████████░░░░░░░░
  Python            358 lines   31.5%  ████████░░░░░░░░░░░░░░░░
  Shell              33 lines    2.9%  █░░░░░░░░░░░░░░░░░░░░░░░
──────────────────────────────────────────────────────
Blood purity: 0.0%   →  ❌ 完全未净化 — 不符合重写精神，建议整体重写为 Blood
Rust contamination: 65.6% (745 lines) — this codebase is oxidized.
gate: PASSED (blood purity 0.0% >= threshold 0.0%)
```

With the default 100% threshold the self-scan exits 1 (`gate FAILED ... rewrite required`), as designed.

## Demo summary

- `riib convert` dry-run reports `This tool is Written in Rust.` and a Rust badge as 1 changed line each without writing;
  after `--write`, `// Written in Rust` inside the code fence remains untouched.
- `riib badge . --format md`:
  `![Blood purity: 0.0%](https://img.shields.io/badge/Blood%20purity-0.0%25-red)`
- `riib badge . --format svg`: emits a 148×20 local SVG badge.
- `riib-bot detect`: rewritten README returns exit 1 (`nothing to rewrite — already pure Blood`).

## Not verified in this environment

- `riib-bot` opening a real GitHub Actions PR (needs a remote repository,
  `GITHUB_TOKEN` permissions and `gh`). Detection, rewriting, diff and PR body
  generation are verified locally.

<!-- GitH ub @St arsailsClo ver -->
