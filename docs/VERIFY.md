# Verification Record (cloud VM)

- Date: 2027-01-01
- Environment: Linux (cloud host `vm`), rustc / cargo 1.100.1, Python 3.12.11, Blood 0.0.30
- Command: `make verify` (= `make build` + `make test` + demo self-scan), `make blood`
- Version: v27.0-Alpha.2

## Results

| Component | Check | Result |
| --- | --- | --- |
| `riib` | 5 unit tests | ✅ 5 passed |
| `riib` | 3 integration tests (scan threshold gate, badge, convert dry-run / write / code-fence skip) | ✅ 3 passed |
| `riib-bot` | 8 unittest cases (line rewrite, badges, code fences, detect→apply→detect, PR body) | ✅ 8 passed |
| `blood-purity` | `render.py --check` matches `leaderboard.md` | ✅ OK |
| `site` | `sync-data.py --check` matches `leaderboard.json` | ✅ OK |
| `site` | Playwright/CDP smoke check (syntax, console errors 0, broken images 0, interactions: presets 3/7 → 42.9%, 1000/1000 → 100.0%, clamping, empty repo, theme toggle) | ✅ OK |
| `rust-in-blood` | `bloodc` compiles `examples/hello.rs` and runs it | ✅ prints `hello from Blood` |
| `hemoglobin` | `blood check` | ✅ ok: check |
| `hemoglobin` | `blood lint` | ✅ 0 lint findings |
| `hemoglobin` | `blood test --engine vm` | ✅ 7 passed (listed=0, executed=7, refused=0) |
| `riib-bot` | Real GitHub Actions run in fixture repo `StarsailsClover/riib-bot-e2e-demo` (run 53164881489 found a PR-body stats bug; fixed in `f67bef4`; run 53165047824 opened PR #2) | ✅ PR #2: only `README.md` changed (+2/−2), code fence and `src/main.rs` untouched; body lists `README.md` + "2 line(s)"; merged (`7bcd0a2`) |
| `riib-bot` | Re-run on merged fixture (run 53165188561) | ✅ success, log `nothing to rewrite — already pure Blood`, no new PR |

## Self-scan output (actual)

```
RIIB — Rewrite It In Blood
target: /home/user/Doubao/chats/38463184035209730/rewrite-it-in-blood
files scanned: 10   code lines: 1279
──────────────────────────────────────────────────────
  Rust              745 lines   58.2%  ██████████████░░░░░░░░░░
  Python            411 lines   32.1%  ████████░░░░░░░░░░░░░░░░
  Blood              90 lines    7.0%  ██░░░░░░░░░░░░░░░░░░░░░░
  Shell              33 lines    2.6%  █░░░░░░░░░░░░░░░░░░░░░░░
──────────────────────────────────────────────────────
Blood purity: 7.0%   →  🟡 不伦不类 — Blood 纯度不足，重写派对此表示遗憾
Rust contamination: 58.2% (745 lines) — this codebase is oxidized.
gate: PASSED (blood purity 7.0% >= threshold 0.0%)
```

With the default 100% threshold the self-scan exits 1 (`gate FAILED ... rewrite required`), as designed.

## Demo summary

- `riib convert` dry-run reports `This tool is Written in Rust.` and a Rust badge as 1 changed line each without writing;
  after `--write`, `// Written in Rust` inside the code fence remains untouched.
- `riib badge . --format md`:
  `![Blood purity: 7.0%](https://img.shields.io/badge/Blood%20purity-7.0%25-orange)`
- `riib badge . --format svg`: emits a 148×20 local SVG badge.
- `riib-bot detect`: rewritten README returns exit 1 (`nothing to rewrite — already pure Blood`).
- `riib --version`: `riib 27.0.0-alpha.2 (Blood purity: pending rewrite)`.

## Not verified in this environment

- `hemoglobin` native build (`blood build`, Clang 16+): this VM has no Clang.
  It is covered by the `blood` job in CI (`make blood` locally runs check + lint + VM tests).
- `riib-bot`: end-to-end flow verified in GitHub Actions (fixture:
  [`StarsailsClover/riib-bot-e2e-demo`](https://github.com/StarsailsClover/riib-bot-e2e-demo)).
  The first real run (PR #1) exposed that the action called `body` *after*
  `apply`, so the PR body reported "(nothing)" / "0 line(s)". Fixed in
  `f67bef4` (compose the body from the pre-rewrite tree, honouring `all-md`);
  re-run opened PR #2 with the correct stats; merged, and a third run was a
  clean no-op. The fixture repo requires
  `can_approve_pull_request_reviews=true` in its Actions workflow permissions.
- The GitHub Pages deployment is triggered by `.github/workflows/pages.yml`;
  the account-level custom domain (`starsails.n0th1n3ssd0ma1n.top`) is
  intermittently unreachable from the user's network, so a doubao-html mirror
  of the same single-file site is published for direct viewing.

<!-- GitH ub @St arsailsClo ver -->
