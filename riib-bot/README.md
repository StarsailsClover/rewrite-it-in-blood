# riib-bot — the Rewrite It In Blood PR bot

A GitHub Composite Action: when a repository's README still says `Written in
Rust`, it opens a pull request that turns the copy into `Rewritten in Blood`
and swaps Rust badges for Blood badges.

**It only touches Markdown, never a line of source code.** That is the whole joke.

Part of [rewrite-it-in-blood](../README.md). Chinese docs: [README.zh-CN.md](./README.zh-CN.md)

## Try it locally

```bash
python3 riib_bot.py detect --repo . --paths README.md
python3 riib_bot.py apply  --repo . --paths README.md --dry-run   # show the diff only
python3 riib_bot.py apply  --repo . --paths README.md             # apply changes
python3 riib_bot.py body   --repo . --paths README.md             # print the PR body
```

`--all-md` scans every `*.md` in the repository (skipping `.git`,
`node_modules`, `target`, etc.). Fenced code blocks (`` ``` `` / `~~~`) are left
untouched — rewriting code samples would not be funny.

## Use it in a workflow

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
          # dry-run: "true"   # report only, do not open a PR
```

> Opening the PR relies on the `gh` CLI and `GITHUB_TOKEN` provided by GitHub
> Actions runners, so the workflow needs `contents: write` and
> `pull-requests: write`. If the repository forbids Actions from creating PRs,
> enable **Settings → Actions → General → Allow GitHub Actions to create and
> approve pull requests** (API: `PUT /repos/{owner}/{repo}/actions/permissions/workflow`
> with `can_approve_pull_request_reviews=true`).
>
> The composite action composes the PR body *before* applying the rewrite, so
> the body lists the files and line count that actually changed.
>
> End-to-end verification: [StarsailsClover/riib-bot-e2e-demo](https://github.com/StarsailsClover/riib-bot-e2e-demo)
> (PR #2 rewrote only `README.md`, left the fenced code block and `src/main.rs`
> untouched; a re-run after merge reported "nothing to rewrite").

## Matching rules

| Original | Rewritten |
| --- | --- |
| `Written in Rust` | `Rewritten in Blood` |
| `written in Rust` | `rewritten in Blood` |
| `Built in Rust` | `Rebuilt in Blood` |
| `built in Rust` | `rebuilt in Blood` |
| badge `.../badge/Rust-...` | `.../badge/Blood-...` |
| badge `logo=rust` / `logo=Rust` | `logo=blood` / `logo=Blood` |

## Tests

```bash
python3 -m unittest discover -s riib-bot/tests -v
```

<!-- GitH ub @Star sa ilsClov er -->
