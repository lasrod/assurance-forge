"""Every gap the security pages name is still an open issue.

docs/security/owasp.md and asvs-5-l2.md say of each practice, risk and
requirement not met what is missing, and in which issue. When that issue is
closed, the page is behind. Needs `gh`, so it runs weekly and not on a change.

    python .github/scripts/owasp_gaps.py

Its tests: `python -m unittest discover -s .github/scripts`.
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PAGES = ["docs/security/owasp.md", "docs/security/asvs-5-l2.md"]
OPEN_GAP = {"partly", "not yet"}


def gaps(page: str) -> list[tuple[str, list[int]]]:
    """Each row not met, by its first cell, with the issues its last cell names."""
    found = []
    for line in page.splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split(" | ")]
        # The heading of a table that counts statuses has their words too.
        if line.startswith("|") and cells[0] != "Chapter" and len(cells) > 2 and OPEN_GAP & set(cells[1:4]) and cells[-1] not in OPEN_GAP:
            found.append((cells[0], [int(number) for number in re.findall(r"#(\d+)\b", cells[-1])]))
    return found


def problems(found: list[tuple[str, list[int]]], is_open: dict[int, bool]) -> list[str]:
    out = []
    for row, issues in found:
        if not issues:
            out.append(f"{row}: names no issue for what is missing")
        out += [f"{row}: #{issue} is closed; is the gap?" for issue in issues if not is_open[issue]]
    return out


def main() -> int:
    found = [gap for page in PAGES for gap in gaps((ROOT / page).read_text(encoding="utf-8"))]
    numbers = {issue for _, issues in found for issue in issues}
    is_open = {
        number: subprocess.run(
            ["gh", "api", f"repos/lasrod/assurance-forge/issues/{number}", "--jq", ".state"],
            check=True, capture_output=True, text=True,
        ).stdout.strip() == "open"
        for number in sorted(numbers)
    }
    wrong = problems(found, is_open)
    print("\n".join(wrong) or f"{len(found)} gaps, each with an open issue")
    return 1 if wrong or not found else 0


if __name__ == "__main__":
    sys.exit(main())
