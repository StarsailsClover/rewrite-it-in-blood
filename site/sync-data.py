#!/usr/bin/env python3
"""Sync the leaderboard JSON embedded in site/index.html with blood-purity/leaderboard.json.

The static site is a single self-contained HTML file (no fetch), so the data is
inlined between the `leaderboard-data` markers. Run this script after editing
`blood-purity/leaderboard.json`; `--check` fails when the site is out of date.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SITE = ROOT / "site" / "index.html"
SOURCE = ROOT / "blood-purity" / "leaderboard.json"
START = "/* leaderboard-data:start */"
END = "/* leaderboard-data:end */"


def render_block(data: dict) -> str:
    body = json.dumps(data, ensure_ascii=False, indent=2)
    return f"{START}\nconst LEADERBOARD = {body};\n{END}"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="exit 1 if site/index.html is out of date")
    parser.add_argument("--write", action="store_true", help="rewrite the embedded data block")
    args = parser.parse_args()

    html = SITE.read_text(encoding="utf-8")
    data = json.loads(SOURCE.read_text(encoding="utf-8"))
    start = html.find(START)
    end = html.find(END)
    if start == -1 or end == -1 or end < start:
        print(f"error: data markers not found in {SITE}", file=sys.stderr)
        return 2

    updated = html[:start] + render_block(data) + html[end + len(END):]

    if args.check:
        if updated != html:
            print(
                "site/index.html is out of date with blood-purity/leaderboard.json "
                "(run: python3 site/sync-data.py --write)",
                file=sys.stderr,
            )
            return 1
        print("site/index.html matches blood-purity/leaderboard.json")
        return 0

    if args.write:
        if updated != html:
            SITE.write_text(updated, encoding="utf-8")
            print("updated site/index.html")
        else:
            print("site/index.html already up to date")
        return 0

    parser.print_help()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
