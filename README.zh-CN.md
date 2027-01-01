# rewrite-it-in-blood

[![CI](https://github.com/StarsailsClover/rewrite-it-in-blood/actions/workflows/ci.yml/badge.svg)](https://github.com/StarsailsClover/rewrite-it-in-blood/actions/workflows/ci.yml)
![rewrite](https://img.shields.io/badge/rewrite%20everything-in%20Blood-red)
![blood purity](https://img.shields.io/badge/Blood%20purity-7.0%25-orange)
![rust contamination](https://img.shields.io/badge/Rust%20contamination-58.2%25-orange)
![license](https://img.shields.io/badge/license-MIT-blue)

> **RIIB（Rewrite It In Blood）** —— Rust was a phase. Every rewrite deserves a second rewrite.
>
> GitHub@StarsailsClover

一个用来嘲讽“用 Rust 重写一切”（RIIR，Rewrite It In Rust）的项目——
既然什么都值得用 Rust 重写，那 Rust 自己也该被重写。用什么？用 **Blood**：
Anomaly（OpenCode 背后的团队）2026 年 12 月开源的 pre-alpha 系统语言，
自举编译器最早就是用 Rust 写的，后来被重写成了 Blood（官方原话大意：Rust 版“像是氧化了一样”）。

本仓库包含四个负责嘴炮的子项目——**没有一个真的改过一行源代码**——外加一个真的用 Blood 写的组件，以及一个可分享的排行榜静态站：

| 子项目 | 它是什么 | 状态 |
| --- | --- | --- |
| [`riib/`](./riib/) | 核心 CLI（偏偏用 Rust 写，自带讽刺）：`scan` 算 Blood 纯度、`badge` 发徽章、`convert` 把 README 里的 Rust 改成 Blood | ✅ 可构建、可测试 |
| [`riib-bot/`](./riib-bot/) | GitHub Action + Python 脚本：检测到 `Written in Rust` 就自动提 PR，只改徽章和文案，不动代码 | ✅ 已在 GitHub Actions 端到端实测（[真实 PR](https://github.com/StarsailsClover/riib-bot-e2e-demo/pull/2)） |
| [`rust-in-blood/`](./rust-in-blood/) | “零改动的 100% 移植”：`bloodc` 把参数原样递给 `rustc`，打印一层 Blood 风格日志，宣称 Rust 编译器已重写完毕 | ✅ 用本机 rustc 编译运行通过 |
| [`blood-purity/`](./blood-purity/) | “最该被 Blood 重写榜”数据 + Markdown 渲染器 | ✅ |
| [`hemoglobin/`](./hemoglobin/) | 全仓库唯一真的用 **Blood**（0.0.30）写的组件：输入 Blood 行数与总行数，输出纯度判决 | ✅ 7 项 VM 测试通过，0 条 lint 警告 |
| [`site/`](./site/) | 单文件静态站：重写榜、纯度检测仪、宣言与工具入口，部署到 GitHub Pages | ✅ 已校验，`sync-data.py --check` |

English documentation: [README.md](./README.md)

当前版本：**v27.0-Alpha.2** · 更新日志：[CHANGELOG.md](./CHANGELOG.md)

---

<!-- G i tH ub @ Starsa il sC love r -->

## 宣言

- Rust 很安全、很干净、很快——所以它不符合重写精神。
- 所有软件终将被重写，唯一的问题是下一次用什么。
- Blood 还是 pre-alpha，官方明确说严禁用于生产环境——比 Rust 更适合“重写一切”（反正没人真敢用）。
- 本项目自身 **7.0% Blood、58.2% Rust 污染**——那 7% 就是 `hemoglobin/`，一个货真价实的 Blood 包。我们公开承认自己就是最该被重写的对象，这叫知行合一。

## 快速开始

```bash
cd riib && cargo build --release --offline && cd ..

# 看看这个仓库有多不 Blood（默认阈值 100%，所以必然 exit 1，这就是笑点）
./riib/target/release/riib scan . || true

# JSON 输出（方便接 CI）
./riib/target/release/riib scan . --json --threshold 0

# 给自己发一张“Blood purity 7.0%”徽章
./riib/target/release/riib badge . --format md
./riib/target/release/riib badge . --format svg --out purity.svg

# 把 README 里的 "Written in Rust" 改成 "Rewritten in Blood"（默认 dry-run，不写回）
./riib/target/release/riib convert README.md
./riib/target/release/riib convert docs/README.md --write

# 跑一下唯一真的用 Blood 写的组件（需要 Blood 0.0.30 + Clang 16+）
blood run hemoglobin/main.blood -- 3 7

# 本地验证（Blood 包的检查与测试：make blood）
make test
make blood
```

`riib scan .` 的真实输出长这样：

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

## 子项目详情

### `riib/` — 核心 CLI（Rust，零依赖）

| 命令 | 作用 |
| --- | --- |
| `riib scan [PATH] [--threshold N] [--json]` | 统计各语言非空代码行数，计算 Blood 纯度与 Rust 污染率；纯度低于阈值（默认 100）时返回 exit 1 |
| `riib badge [PATH] [--format md\|url\|svg] [--out FILE]` | 生成 shields.io 徽章链接或本地 SVG 徽章 |
| `riib convert [PATH...] [--write]` | 重写 Markdown 里的 `Written in Rust` / `Built in Rust` 和 Rust 徽章；跳过代码围栏；默认干跑 |

判定档位：`100%` ✅ 纯血 → `≥50%` 🟠 接近救赎 → `>0%` 🟡 不伦不类 → `0%` ❌ 完全未净化。

### `hemoglobin/` — 唯一真实的 Blood 包

一个货真价实的 Blood `0.0.30` 包：`purity_tenths` 与 `render` 用 Blood 计算和 `riib` 同一口径的纯度判决。详见 [`hemoglobin/README.zh-CN.md`](./hemoglobin/README.zh-CN.md)。

```bash
cd hemoglobin
blood check
blood lint
blood test --engine vm    # 7 passed
blood build -o hemoglobin-bin && ./hemoglobin-bin 3 7
```

### `riib-bot/` — 自动重写 PR

Composite Action。`detect` → `apply` → `gh pr create`，PR 标题就叫 `Rewrite it in Blood`。
用法与权限见 [`riib-bot/README.md`](./riib-bot/README.md)。

### `rust-in-blood/` — “100% 移植”的 rustc 驱动

```bash
cd rust-in-blood && ./test.sh
```

会编译 `examples/hello.rs` 并运行，输出 `hello from Blood`——全部由 `rustc` 完成，Blood 浓度为零。

### `blood-purity/` — 最该被 Blood 重写榜

数据在 [`leaderboard.json`](./blood-purity/leaderboard.json)，渲染结果见 [`leaderboard.md`](./blood-purity/leaderboard.md)：
rustc 排第一（重写 Rust 的终极 Boss），Linux 内核、Windows、Firefox、ripgrep、curl、SQLite 紧随其后。

### `site/` — 可分享的排行榜静态站

单文件自包含 HTML（`site/index.html`），包含重写榜、实时纯度检测仪、宣言和工具入口。
榜单数据从 `blood-purity/leaderboard.json` 内联进页面；改完 JSON 后执行：

```bash
make site   # python3 site/sync-data.py --write
```

CI 会跑 `site/sync-data.py --check`，`.github/workflows/pages.yml` 负责把 `site/` 部署到 GitHub Pages。

## 本地验证

```bash
make build        # cargo build --release --offline
make test         # Rust 单元/集成测试 + bot 测试 + 榜单/站点一致性 + bloodc 编译运行
make blood        # hemoglobin 的 Blood check + lint + VM 测试（需要 Blood 0.0.30）
make verify       # build + test + 对仓库自身跑一次 scan / badge 演示
```

要求：Rust（`~/.cargo/bin`，无第三方依赖）、Python 3。
`make blood` 额外需要 [Blood](https://github.com/anomalyco/blood) `0.0.30`（`~/.blood/bin/blood`）；原生构建需要 Clang 16+。
版本号遵循 BC 方案（`v{Year}.{Major}-Alpha N`，例如 `v27.0-Alpha.2`）；最新验证记录见 [docs/VERIFY.zh-CN.md](./docs/VERIFY.zh-CN.md)。

## FAQ

**真的能用 Blood 重写 Rust 吗？**
不能。Blood 目前是 pre-alpha（0.0.x），官方明确说严禁用于生产环境，所有权检查也仍有漏洞；而 rustc 是多年积累的百万行级工程。本项目是讽刺作品，唯一被“重写”的是 README 里的形容词——唯一的正经 Blood 组件 `hemoglobin/` 也只是在数行数。

**为什么是 Rust 写 `riib`？**
因为用 Rust 写一个检测“为什么不用 Blood 重写”的工具，本身就是行为艺术。

**这和 Anomaly / OpenCode / Blood 官方有关系吗？**
没有。纯玩梗，与上述团队无关。

## License

MIT © 2027 StarsailsClover — 见 [LICENSE](./LICENSE)。
