# 验证记录（云电脑 vm）

- 日期：2027-01-01
- 环境：Linux（云主机 `vm`），rustc / cargo 1.100.1，Python 3.12.11
- 命令：`make verify`（= `make build` + `make test` + 自检演示）
- 版本：v27.0-Alpha.1

## 结果

| 组件 | 检查 | 结果 |
| --- | --- | --- |
| `riib` | 单元测试 5 项 | ✅ 5 passed |
| `riib` | 集成测试 3 项（scan 阈值门禁、badge、convert 干跑/写回/跳过代码围栏） | ✅ 3 passed |
| `riib-bot` | unittest 8 项（行改写、徽章、代码围栏、detect→apply→detect、PR 正文） | ✅ 8 passed |
| `blood-purity` | `render.py --check` 与 `leaderboard.md` 一致 | ✅ OK |
| `rust-in-blood` | `bloodc` 编译 `examples/hello.rs` 并运行 | ✅ 输出 `hello from Blood` |

## 自扫描输出（真实输出）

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

默认阈值 100% 时自扫描返回 exit 1（`gate FAILED ... rewrite required`），符合设计。

## 演示输出摘要

- `riib convert` 干跑：把 `This tool is Written in Rust.` 与 Rust 徽章各记为 1 行改写，不写回；
  `--write` 后代码围栏里的 `// Written in Rust` 保持不变。
- `riib badge . --format md`：
  `![Blood purity: 0.0%](https://img.shields.io/badge/Blood%20purity-0.0%25-red)`
- `riib badge . --format svg`：输出 148×20 的本地 SVG 徽章。
- `riib-bot detect`：改写后的 README 返回 exit 1（`nothing to rewrite — already pure Blood`）。

## 未在本环境验证的部分

- `riib-bot` 的 GitHub Actions 真实开 PR 流程（需要仓库远端、`GITHUB_TOKEN` 权限与 `gh`）。
  已在本地验证检测、改写、diff、PR 正文生成。

<!-- GitHub@ Starsai lsClover -->
