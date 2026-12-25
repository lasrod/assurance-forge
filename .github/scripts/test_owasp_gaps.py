"""A gap whose issue is closed, or that names none, is found.

    python -m unittest discover -s .github/scripts
"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import owasp_gaps  # noqa: E402

PAGE = """
| Practice | Status | Evidence | Gaps |
|---|---|---|---|
| A | met | done in #1 | |
| B | partly | some, in #2 | the rest (#3, #4) |
| V1.2.3 | 1 | What it asks | not yet | nothing yet |
| **partly** | 5 |
"""


class Gaps(unittest.TestCase):
    def test_the_rows_not_met_are_read_with_the_issues_of_their_gaps(self) -> None:
        self.assertEqual(owasp_gaps.gaps(PAGE), [("B", [3, 4]), ("V1.2.3", [])])

    def test_a_closed_issue_and_a_gap_without_one_are_found(self) -> None:
        wrong = owasp_gaps.problems(owasp_gaps.gaps(PAGE), {3: True, 4: False})
        self.assertEqual(len(wrong), 2)
        self.assertIn("#4 is closed", wrong[0])
        self.assertIn("V1.2.3", wrong[1])

    def test_the_repositorys_pages_have_gaps_and_each_names_an_issue(self) -> None:
        found = [
            gap
            for page in owasp_gaps.PAGES
            for gap in owasp_gaps.gaps((owasp_gaps.ROOT / page).read_text(encoding="utf-8"))
        ]
        self.assertTrue(found)
        for row, issues in found:
            self.assertTrue(issues, row)


if __name__ == "__main__":
    unittest.main()
