# 验证记录（云电脑 vm）

- 日期：2027-01-01
- 环境：Linux（云主机 `vm`），rustc / cargo 1.100.1，Python 3.12.11，Blood 0.0.30
- 命令：`make verify`（= `make build` + `make test` + 自检演示）、`make blood`
- 版本：v27.0-Alpha.2

## 结果

| 组件 | 检查 | 结果 |
| --- | --- | --- |
| `riib` | 单元测试 5 项 | ✅ 5 passed |
| `riib` | 集成测试 3 项（scan 阈值门禁、badge、convert 干跑/写回/跳过代码围栏） | ✅ 3 passed |
| `riib-bot` | unittest 8 项（行改写、徽章、代码围栏、detect→apply→detect、PR 正文） | ✅ 8 passed |
| `blood-purity` | `render.py --check` 与 `leaderboard.md` 一致 | ✅ OK |
| `site` | `sync-data.py --check` 与 `leaderboard.json` 一致 | ✅ OK |
| `site` | Playwright/CDP 冒烟（语法、控制台报错 0、裂图 0；交互：预设 3/7 → 42.9%、1000/1000 → 100.0%、封顶、空仓库、主题切换） | ✅ OK |
| `rust-in-blood` | `bloodc` 编译 `examples/hello.rs` 并运行 | ✅ 输出 `hello from Blood` |
| `hemoglobin` | `blood check` | ✅ ok: check |
| `hemoglobin` | `blood lint` | ✅ 0 条 lint 警告 |
| `hemoglobin` | `blood test --engine vm` | ✅ 7 passed（listed=0, executed=7, refused=0） |
| `riib-bot` | 在测试仓库 `StarsailsClover/riib-bot-e2e-demo` 跑真实 GitHub Actions（run 53164881489 发现 PR 正文统计 bug，已在 `f67bef4` 修复；run 53165047824 开出 PR #2） | ✅ PR #2 只改 `README.md`（+2/−2），代码围栏与 `src/main.rs` 未动；正文列出 `README.md` 和“2 line(s)”；已合并（`7bcd0a2`） |
| `riib-bot` | 合并后重跑测试仓库工作流（run 53165188561） | ✅ success，日志 `nothing to rewrite — already pure Blood`，未再开新 PR |

## 自扫描输出（真实输出）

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

默认阈值 100% 时自扫描返回 exit 1（`gate FAILED ... rewrite required`），符合设计。

## 演示输出摘要

- `riib convert` 干跑：把 `This tool is Written in Rust.` 与 Rust 徽章各记为 1 行改写，不写回；
  `--write` 后代码围栏里的 `// Written in Rust` 保持不变。
- `riib badge . --format md`：
  `![Blood purity: 7.0%](https://img.shields.io/badge/Blood%20purity-7.0%25-orange)`
- `riib badge . --format svg`：输出 148×20 的本地 SVG 徽章。
- `riib-bot detect`：改写后的 README 返回 exit 1（`nothing to rewrite — already pure Blood`）。
- `riib --version`：`riib 27.0.0-alpha.2 (Blood purity: pending rewrite)`。

## 未在本环境验证的部分

- `hemoglobin` 原生构建（`blood build`，需 Clang 16+）：本机没有 Clang。
  由 CI 的 `blood` job 覆盖（本地 `make blood` 跑的是 check + lint + VM 测试）。
- `riib-bot`：已在 GitHub Actions 中端到端验证（测试仓库：
  [`StarsailsClover/riib-bot-e2e-demo`](https://github.com/StarsailsClover/riib-bot-e2e-demo)）。
  第一次真实运行（PR #1）暴露出 Action 在 `apply` 之后才调用 `body`，导致 PR 正文显示“(nothing)”和“0 line(s)”。
  已在 `f67bef4` 修复（在改写前生成正文，并正确传递 `all-md`）；重跑开出正文统计正确的 PR #2；合并后第三次运行干净返回 no-op。
  该测试仓库需开启 Actions 工作流权限 `can_approve_pull_request_reviews=true`。
- GitHub Pages 部署由 `.github/workflows/pages.yml` 触发；账号级自定义域名（`starsails.n0th1n3ssd0ma1n.top`）在用户网络下间歇性不可达，
  因此同一份单文件站点另发布了一份 doubao-html 镜像以便直接打开。

<!-- GitHub@ Starsai lsClover -->
