# riib — Rewrite It In Blood CLI

零依赖的 Rust CLI：统计代码库的 **Blood 纯度** 与 **Rust 污染率**，生成
“Blood purity” 徽章，并把 Markdown 里的 “Written in Rust” 改写为
“Rewritten in Blood”。

属于 [rewrite-it-in-blood](../README.zh-CN.md) 项目。English docs: [README.md](./README.md)

```bash
cargo build --release --offline
./target/release/riib scan .            # 默认阈值 100%，非纯 Blood 仓库 exit 1
./target/release/riib scan . --json --threshold 0
./target/release/riib badge . --format md
./target/release/riib badge . --format svg --out purity.svg
./target/release/riib convert README.md           # 干跑
./target/release/riib convert README.md --write   # 写回
```

| 命令 | 作用 |
| --- | --- |
| `scan [PATH] [--threshold N] [--json]` | 统计各语言非空代码行数，计算 Blood 纯度与 Rust 污染率；低于阈值（默认 100）返回 exit 1 |
| `badge [PATH] [--format md\|url\|svg] [--out FILE]` | 生成 shields.io 徽章或本地 SVG |
| `convert [PATH...] [--write]` | 重写 Markdown 里的 `Written in Rust` / `Built in Rust` 与 Rust 徽章；跳过代码围栏；默认干跑 |

判定档位：`100%` 纯血 · `≥50%` 接近救赎 · `>0%` 不伦不类 · `0%` 完全未净化。

测试：`cargo test --offline`（5 个单元测试 + 3 个 CLI 集成测试）。

<!-- GitH ub@ Starsa ilsClo ver -->
