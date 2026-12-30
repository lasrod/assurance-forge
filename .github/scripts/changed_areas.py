"""Prints, for CI's Changed areas job, each area of .github/areas.toml as
`<area>=true` or `<area>=false`, from the changed files on stdin, one to a
line; with --all, every area as true. A file no area names needs every area.
With --short, for a draft or a pull request into another branch than main, the
areas that take long are false.
"""

from __future__ import annotations

import sys
import tomllib
from pathlib import Path

RULES = Path(__file__).resolve().parents[1] / "areas.toml"

# What a draft leaves until it is ready for review, and a pull request until it
# is into main: builds and tests of tens of
# minutes. Its Interface check fails, so it is not taken for a tested one.
LONG = frozenset({"rust", "ui", "website", "packages"})


def matches(file: str, pattern: str) -> bool:
    if pattern == "/*.md":
        return "/" not in file and file.endswith(".md")
    return file.startswith(pattern) if pattern.endswith("/") else file == pattern


def areas_of(files: list[str], rules: dict) -> set[str]:
    needed: set[str] = set()
    for file in files:
        named = {area for area, patterns in rules["areas"].items() if any(matches(file, p) for p in patterns)}
        if not named and not any(matches(file, p) for p in rules["none"]):
            return set(rules["areas"])
        needed |= named
    return needed


def main() -> None:
    rules = tomllib.loads(RULES.read_text(encoding="utf-8"))
    if "--all" in sys.argv[1:]:
        needed = set(rules["areas"])
    else:
        needed = areas_of([line for line in sys.stdin.read().splitlines() if line], rules)
    if "--short" in sys.argv[1:]:
        needed -= LONG
    for area in rules["areas"]:
        print(f"{area}={'true' if area in needed else 'false'}")


if __name__ == "__main__":
    main()
