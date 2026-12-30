"""CI's changed areas are the ones .github/areas.toml's examples say.

    python -m unittest discover -s .github/scripts
"""

from __future__ import annotations

import subprocess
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

    def test_a_draft_leaves_out_what_takes_long(self) -> None:
        self.assertLessEqual(changed_areas.LONG, set(RULES["areas"]))
        said = subprocess.run(
            [sys.executable, changed_areas.__file__, "--draft"],
            input="crates/af-mcp/src/main.rs\ndocs/index.md\n", capture_output=True, text=True, check=True,
        ).stdout.split()
        self.assertEqual({line for line in said if line.endswith("=true")}, {"docs=true", "capabilities=true", "assurance=true"})
        self.assertEqual(len(said), len(RULES["areas"]))


if __name__ == "__main__":
    unittest.main()
