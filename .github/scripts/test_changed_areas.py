"""CI's changed areas are the ones .github/areas.toml's examples say.

    python -m unittest discover -s .github/scripts
"""

from __future__ import annotations

import sys
import tomllib
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import changed_areas  # noqa: E402

RULES = tomllib.loads(changed_areas.RULES.read_text(encoding="utf-8"))


class Areas(unittest.TestCase):
    def test_the_examples(self) -> None:
        for file, areas in RULES["examples"].items():
            with self.subTest(file):
                self.assertEqual(changed_areas.areas_of([file], RULES), set(areas))

    def test_several_files_need_the_areas_of_each(self) -> None:
        self.assertEqual(changed_areas.areas_of(["README.md", "scripts/x.mjs"], RULES), {"assurance", "scripts"})
        self.assertEqual(changed_areas.areas_of([], RULES), set())


if __name__ == "__main__":
    unittest.main()
