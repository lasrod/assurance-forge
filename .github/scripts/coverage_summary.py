"""Line coverage as a Markdown table, for the Coverage workflow's summary.

    python3 .github/scripts/coverage_summary.py \
        --rust rust-coverage.json --ui ui/coverage/coverage-summary.json

`--rust` is `cargo llvm-cov report --json --summary-only` (LLVM's coverage
export); its files are summed per crate, by the `crates/<name>/` in their
paths. `--ui` is vitest's `json-summary` report (istanbul's). A part not given
has no rows; one given whose file is missing, as when its tests failed,
has a row saying it was not measured. Writes the table to standard
output. It reports and gates nothing (docs/testing/coverage.md).
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

CRATE = re.compile(r"(?:^|(?<=/))crates/([^/]+)/")


def crate_of(filename: str) -> str:
    """The workspace crate a source file belongs to, or "other".

    The last `crates/<name>/` in the path, so that a checkout which is
    itself under a folder named `crates` is read right.
    """
    found = CRATE.findall(filename.replace("\\", "/"))
    return found[-1] if found else "other"


def rust_rows(export: dict) -> tuple[list[tuple[str, int, int]], tuple[int, int]]:
    """Per crate (name, lines, covered), sorted by name, and the totals."""
    per: dict[str, list[int]] = {}
    total = [0, 0]
    for data in export.get("data", []):
        for file in data.get("files", []):
            lines = file["summary"]["lines"]
            row = per.setdefault(crate_of(file["filename"]), [0, 0])
            row[0] += lines["count"]
            row[1] += lines["covered"]
            total[0] += lines["count"]
            total[1] += lines["covered"]
    rows = [(name, count, covered) for name, (count, covered) in sorted(per.items())]
    return rows, (total[0], total[1])


def ui_total(summary: dict) -> tuple[int, int]:
    """(lines, covered) of vitest's json-summary."""
    lines = summary["total"]["lines"]
    return lines["total"], lines["covered"]


def percent(count: int, covered: int) -> str:
    return f"{100 * covered / count:.1f}%" if count else "-"


def row(name: str, count: int, covered: int, bold: bool = False) -> str:
    cells = [name, f"{count:,}", f"{covered:,}", percent(count, covered)]
    if bold:
        cells = [f"**{c}**" for c in cells]
    return "| " + " | ".join(cells) + " |"


# A part the caller did not ask for, as against one asked for and missing.
NOT_GIVEN: dict = {}


def read(path: str | None) -> dict | None:
    """The report at `path`; NOT_GIVEN without one; None if it is missing."""
    if not path:
        return NOT_GIVEN
    if not Path(path).is_file():
        return None
    return json.loads(Path(path).read_text(encoding="utf-8"))


def table(rust: dict | None, ui: dict | None) -> str:
    out = [
        "## Line coverage",
        "",
        "| Crate or part | Lines | Covered | Line coverage |",
        "|---|--:|--:|--:|",
    ]
    if rust is None:
        out.append("| Rust | | | not measured |")
    elif rust is not NOT_GIVEN:
        rows, (count, covered) = rust_rows(rust)
        out.extend(row(name, c, cov) for name, c, cov in rows)
        out.append(row("Rust, all crates", count, covered, bold=True))
    if ui is None:
        out.append("| ui/src | | | not measured |")
    elif ui is not NOT_GIVEN:
        count, covered = ui_total(ui)
        out.append(row("ui/src (unit tests)", count, covered, bold=True))
    return "\n".join(out) + "\n"


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--rust", help="cargo llvm-cov's JSON summary")
    parser.add_argument("--ui", help="vitest's coverage-summary.json")
    args = parser.parse_args(argv)
    sys.stdout.write(table(read(args.rust), read(args.ui)))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
