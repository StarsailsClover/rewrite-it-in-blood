# riib-bot — Rewrite It In Blood 自动 PR 机器人

一个 GitHub Composite Action：发现仓库里的 README 还写着 `Written in Rust`，
就自动开一个 PR，把文案改成 `Rewritten in Blood`、把 Rust 徽章改成 Blood 徽章。

**它只动 Markdown，不动一行源代码。** 这就是全部笑点。

属于 [rewrite-it-in-blood](../README.zh-CN.md) 项目。English docs: [README.md](./README.md)

## 本地试用

```bash
python3 riib_bot.py detect --repo . --paths README.md
python3 riib_bot.py apply  --repo . --paths README.md --dry-run   # 只看 diff
python3 riib_bot.py apply  --repo . --paths README.md             # 真正改文件
python3 riib_bot.py body   --repo . --paths README.md             # 打印 PR 正文
```

`--all-md` 会扫描仓库里全部 `*.md`（跳过 `.git` / `node_modules` / `target` 等）。
代码围栏（`` ``` `` / `~~~`）里的内容不会被改，因为改代码就不好笑了。

## 在 workflow 里使用

```yaml
name: riib-bot
on: [push]

permissions:
  contents: write
  pull-requests: write

jobs:
  rewrite:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: StarsailsClover/rewrite-it-in-blood/riib-bot@main
        with:
          paths: "README.md docs/*.md"
          # dry-run: "true"   # 只想看报告、不想真开 PR 时打开
```

> 开 PR 依赖 GitHub Actions runner 自带的 `gh` CLI 与 `GITHUB_TOKEN`，
> 所以 workflow 需要 `contents: write` 和 `pull-requests: write` 权限。
> 本地测试只验证检测、改写、diff 与 PR 正文生成，不联网。

## 匹配规则

| 原文 | 改写后 |
|---|---|
| `Written in Rust` | `Rewritten in Blood` |
| `written in Rust` | `rewritten in Blood` |
| `Built in Rust` | `Rebuilt in Blood` |
| `built in Rust` | `rebuilt in Blood` |
| 徽章 `.../badge/Rust-...` | `.../badge/Blood-...` |
| 徽章 `logo=rust` / `logo=Rust` | `logo=blood` / `logo=Blood` |

## 测试

```bash
python3 -m unittest discover -s riib-bot/tests -v
```

<!-- Gi tHub @S tar sailsC lover -->
