#!/usr/bin/env python3
"""Render the 最该被 Blood 重写榜 from leaderboard.json as Markdown."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def render_markdown(data: dict) -> str:
    lines: list[str] = []
    lines.append(f"# {data.get('title', '最该被 Blood 重写榜')}")
    lines.append("")
    if data.get("note"):
        lines.append(f"> {data['note']}")
        lines.append("")
    lines.append(f"_更新日期：{data.get('updated', 'unknown')}（更新滞后属于重写的一部分）_")
    lines.append("")
    lines.append("| 排名 | 项目 | 类型 | Blood 纯度 | 重写理由 |")
    lines.append("| ---: | --- | --- | ---: | --- |")
    for e in data.get("entries", []):
        lines.append(
            "| {rank} | **{name}** | {kind} | {purity} | {reason} |".format(
                rank=e.get("rank", "?"),
                name=e.get("name", "??"),
                kind=e.get("kind", "-"),
                purity=e.get("blood_purity", "0.0%"),
                reason=e.get("reason", ""),
            )
        )
    hm = data.get("honorable_mention")
    if hm:
        lines.append("")
        lines.append(
            "**荣誉提名：{name}**（Blood 纯度 {purity}）—— {reason}".format(
                name=hm.get("name", "??"),
                purity=hm.get("blood_purity", "100.0%"),
                reason=hm.get("reason", ""),
            )
        )
    lines.append("")
    lines.append("---")
    lines.append("")
    lines.append("_榜单由 `blood-purity/render.py` 生成；数据纯属讽刺，排名没有依据，但很有道理。_")
    lines.append("")
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Render the Blood rewrite leaderboard")
    parser.add_argument("--input", default=str(HERE / "leaderboard.json"))
    parser.add_argument("--out", help="write the markdown here (default: stdout)")
    parser.add_argument(
        "--check", action="store_true", help="verify --out is up to date with --input"
    )
    args = parser.parse_args(argv)

    data = json.loads(Path(args.input).read_text(encoding="utf-8"))
    rendered = render_markdown(data)

    out = Path(args.out) if args.out else None
    if args.check:
        if out is None:
            out = HERE / "leaderboard.md"
        if not out.exists():
            print(f"leaderboard out of date: {out} does not exist", file=sys.stderr)
            return 1
        if out.read_text(encoding="utf-8") != rendered:
            print(f"leaderboard out of date: run render.py --out {out}", file=sys.stderr)
            return 1
        print(f"leaderboard OK: {out}")
        return 0

    if out:
        out.write_text(rendered, encoding="utf-8")
        print(f"wrote {out}")
    else:
        print(rendered, end="")
    return 0


if __name__ == "__main__":
    sys.exit(main())
