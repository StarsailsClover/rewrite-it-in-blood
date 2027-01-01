#!/usr/bin/env python3
"""RIIB Bot — Rewrite It In Blood.

Opens (or, with --dry-run, merely dreams about) pull requests that change
"Written in Rust" into "Rewritten in Blood". It touches documentation only.
Not one line of source code is harmed, which is exactly the joke.
"""

from __future__ import annotations

import argparse
import difflib
import fnmatch
import os
import subprocess
import sys
from pathlib import Path

REPLACEMENTS = [
    ("Written in Rust", "Rewritten in Blood"),
    ("written in Rust", "rewritten in Blood"),
    ("Written in rust", "Rewritten in Blood"),
    ("written in rust", "rewritten in blood"),
    ("Built in Rust", "Rebuilt in Blood"),
    ("built in Rust", "rebuilt in Blood"),
    ("Built in rust", "Rebuilt in Blood"),
    ("built in rust", "rebuilt in blood"),
]

BADGE_REPLACEMENTS = [
    ("badge/Rust-", "badge/Blood-"),
    ("badge/rust-", "badge/blood-"),
    ("language-Rust", "language-Blood"),
    ("language=rust", "language=blood"),
    ("logo=rust", "logo=blood"),
    ("logo=Rust", "logo=Blood"),
]

PR_TITLE = "Rewrite it in Blood"


def rewrite_line(line: str) -> str:
    out = line
    for old, new in REPLACEMENTS:
        out = out.replace(old, new)
    if any(k in line for k in ("shields.io", "badge/", "<img")):
        for old, new in BADGE_REPLACEMENTS:
            out = out.replace(old, new)
    return out


def rewrite_markdown(text: str) -> tuple[str, int]:
    """Return (rewritten_text, number_of_changed_lines).

    Fenced code blocks are left alone: rewriting a code sample would be an
    actual code change, and we never do those.
    """
    lines = text.splitlines(keepends=True)
    out: list[str] = []
    changed = 0
    in_fence = False
    for line in lines:
        stripped = line.lstrip()
        if stripped.startswith("```") or stripped.startswith("~~~"):
            in_fence = not in_fence
            out.append(line)
            continue
        if in_fence:
            out.append(line)
            continue
        new = rewrite_line(line)
        if new != line:
            changed += 1
        out.append(new)
    return "".join(out), changed


def resolve_targets(repo: Path, patterns: list[str], include_all_md: bool = False) -> list[Path]:
    targets: list[Path] = []
    seen: set[Path] = set()

    def add(p: Path) -> None:
        if p not in seen and p.is_file():
            seen.add(p)
            targets.append(p)

    for pat in patterns:
        # Expand simple globs relative to the repo root; fall back to literal.
        matched = False
        for candidate in repo.glob(pat):
            matched = True
            if candidate.is_dir():
                for md in sorted(candidate.glob("*.md")):
                    add(md)
            else:
                add(candidate)
        if not matched:
            literal = repo / pat
            if literal.exists():
                if literal.is_dir():
                    for md in sorted(literal.glob("*.md")):
                        add(md)
                else:
                    add(literal)

    if include_all_md:
        for md in sorted(repo.rglob("*.md")):
            rel = md.relative_to(repo)
            if any(part in {".git", "node_modules", "target", "dist", "build"} for part in rel.parts):
                continue
            add(md)

    return targets


def plan_rewrite(targets: list[Path]) -> list[tuple[Path, str, str, list[str]]]:
    """Return list of (path, original, rewritten, diff_lines) for files with changes."""
    plans = []
    for path in targets:
        try:
            original = path.read_text(encoding="utf-8")
        except (OSError, UnicodeDecodeError) as exc:
            print(f"riib-bot: skip {path}: {exc}", file=sys.stderr)
            continue
        rewritten, changed = rewrite_markdown(original)
        if changed == 0:
            continue
        diff = list(
            difflib.unified_diff(
                original.splitlines(keepends=True),
                rewritten.splitlines(keepends=True),
                fromfile=f"a/{path.name}",
                tofile=f"b/{path.name}",
            )
        )
        plans.append((path, original, rewritten, diff))
    return plans


def pr_body(changed_files: list[str], total_lines: int) -> str:
    files_md = "\n".join(f"- `{name}`" for name in changed_files) or "- (nothing)"
    return f"""## Rewrite It In Blood (RIIB)

> Rust was a phase. Every rewrite deserves a second rewrite.

This is an automated rewrite. As you can see, it is 100% Blood.

### What changed
{files_md}
- {total_lines} line(s) of documentation, rewritten

### What did NOT change
- every single line of source code
- every dependency
- every test
- the language the project is actually written in

### Why
Rust is a transitional state. Run `riib scan .` and you will find the Blood
purity is 0.0% — **REWRITE REQUIRED**.

---
*Opened by `riib-bot`. Documentation-only: it cannot break anything. Probably.*
"""


def cmd_detect(args: argparse.Namespace) -> int:
    repo = Path(args.repo).resolve()
    targets = resolve_targets(repo, args.paths.split() if args.paths else [], args.all_md)
    plans = plan_rewrite(targets)
    if not plans:
        print("riib-bot: nothing to rewrite — already pure Blood (or already renamed).")
        return 1
    for path, _original, _rewritten, _diff in plans:
        print(f"REWRITE CANDIDATE: {path.relative_to(repo)}")
    print(f"riib-bot: {len(plans)} file(s) deserve a rewrite.")
    return 0


def cmd_apply(args: argparse.Namespace) -> int:
    repo = Path(args.repo).resolve()
    targets = resolve_targets(repo, args.paths.split() if args.paths else [], args.all_md)
    plans = plan_rewrite(targets)
    if not plans:
        print("riib-bot: nothing to rewrite — already pure Blood (or already renamed).")
        return 1
    total_lines = 0
    for path, _original, rewritten, diff in plans:
        print("".join(diff), end="")
        changed = sum(1 for l in diff if l.startswith("+") and not l.startswith("+++"))
        total_lines += changed
        if args.dry_run:
            print(f"riib-bot: would rewrite {path.relative_to(repo)} ({changed} line(s))")
        else:
            path.write_text(rewritten, encoding="utf-8")
            print(f"riib-bot: rewrote {path.relative_to(repo)} ({changed} line(s))")
    verb = "would rewrite" if args.dry_run else "rewrote"
    print(f"riib-bot: {verb} {total_lines} documentation line(s). 0 lines of source code harmed.")
    return 0


def cmd_body(args: argparse.Namespace) -> int:
    repo = Path(args.repo).resolve()
    targets = resolve_targets(repo, args.paths.split() if args.paths else [], args.all_md)
    plans = plan_rewrite(targets)
    names = [str(p[0].relative_to(repo)) for p in plans]
    total_lines = 0
    for _path, _original, _rewritten, diff in plans:
        total_lines += sum(1 for l in diff if l.startswith("+") and not l.startswith("+++"))
    print(pr_body(names, total_lines), end="")
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="RIIB Bot — Rewrite It In Blood")
    sub = parser.add_subparsers(dest="command", required=True)

    for name in ("detect", "apply", "body"):
        p = sub.add_parser(name)
        p.add_argument("--repo", default=".")
        p.add_argument("--paths", default="README.md", help="space-separated globs relative to --repo")
        p.add_argument("--all-md", action="store_true", help="rewrite every *.md in the repo")
        if name == "apply":
            p.add_argument("--dry-run", action="store_true")
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    if args.command == "detect":
        return cmd_detect(args)
    if args.command == "apply":
        return cmd_apply(args)
    if args.command == "body":
        return cmd_body(args)
    return 2


if __name__ == "__main__":
    sys.exit(main())
