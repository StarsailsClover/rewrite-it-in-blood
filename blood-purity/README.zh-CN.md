# blood-purity — 最该被 Blood 重写榜

**“最该被 Blood 重写榜”** 的数据与渲染器。

属于 [rewrite-it-in-blood](../README.zh-CN.md) 项目。English docs: [README.md](./README.md)

| 文件 | 用途 |
| --- | --- |
| [`leaderboard.json`](./leaderboard.json) | 榜单数据：rustc、Linux 内核、Windows、Firefox (Gecko)、ripgrep、curl、SQLite；另设荣誉提名：Blood 编译器自己（已经是 100% Blood——但它曾经是 Rust 写的） |
| [`leaderboard.md`](./leaderboard.md) | 生成的 Markdown（不要手改） |
| [`render.py`](./render.py) | 把 `leaderboard.json` 渲染为 Markdown；`--check` 校验 `leaderboard.md` 是否最新 |

## 用法

```bash
python3 render.py                     # 输出 Markdown 到 stdout
python3 render.py --out leaderboard.md  # 重新生成已提交的榜单
python3 render.py --check             # 榜单过期则失败（CI 使用）
```

排名依据：名气 ÷ 已有 Blood 代码行数。分母恒为 0，所以排名基本靠名气——这就是笑点。

<!-- GitH ub @ Star sai lsC lover -->
