"""The Coverage workflow's table (coverage_summary.py) sums what it is given.

    python -m unittest discover -s .github/scripts
"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import coverage_summary as summary  # noqa: E402


def file(name: str, count: int, covered: int) -> dict:
    return {"filename": name, "summary": {"lines": {"count": count, "covered": covered}}}


RUST = {
    "data": [
        {
            "files": [
                file("/home/runner/work/af/af/crates/af-gsn/src/lib.rs", 100, 90),
                file("/home/runner/work/af/af/crates/af-gsn/src/edit.rs", 50, 10),
                file("C:\\tmp\\af\\crates\\af-terms\\src\\lib.rs", 40, 40),
                file("/home/runner/.cargo/registry/src/x/lib.rs", 10, 0),
            ]
        }
    ]
}

UI = {"total": {"lines": {"total": 200, "covered": 50, "skipped": 0, "pct": 25}}}


class CoverageSummary(unittest.TestCase):
    def test_files_are_summed_per_crate_from_either_separator(self) -> None:
        rows, total = summary.rust_rows(RUST)
        self.assertEqual(
            rows, [("af-gsn", 150, 100), ("af-terms", 40, 40), ("other", 10, 0)]
        )
        self.assertEqual(total, (200, 140))

    def test_the_table_has_a_row_per_crate_the_totals_and_the_interface(self) -> None:
        text = summary.table(RUST, UI)
        self.assertIn("| af-gsn | 150 | 100 | 66.7% |", text)
        self.assertIn("| **Rust, all crates** | **200** | **140** | **70.0%** |", text)
        self.assertIn("| **ui/src (unit tests)** | **200** | **50** | **25.0%** |", text)

    def test_a_part_asked_for_and_missing_says_it_was_not_measured(self) -> None:
        self.assertIsNone(summary.read("no-such-file.json"))
        text = summary.table(None, None)
        self.assertIn("| Rust | | | not measured |", text)
        self.assertIn("| ui/src | | | not measured |", text)

    def test_a_part_not_asked_for_has_no_rows(self) -> None:
        text = summary.table(summary.read(None), UI)
        self.assertNotIn("Rust", text)
        self.assertIn("ui/src (unit tests)", text)
        text = summary.table(RUST, summary.read(None))
        self.assertNotIn("ui/src", text)
        self.assertIn("Rust, all crates", text)

    def test_the_crate_is_the_last_crates_folder_in_the_path(self) -> None:
        self.assertEqual(
            summary.crate_of("/home/me/crates/assurance-forge/crates/af-gsn/src/lib.rs"),
            "af-gsn",
        )

    def test_no_lines_is_a_dash_not_a_division_by_zero(self) -> None:
        self.assertEqual(summary.percent(0, 0), "-")


if __name__ == "__main__":
    unittest.main()
