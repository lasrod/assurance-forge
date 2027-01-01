"""CI's changed areas are the ones .github/areas.toml's examples say.

    python -m unittest discover -s .github/scripts
"""

from __future__ import annotations

import os
import subprocess
import sys
import textwrap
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

    def said(self, files: str, *flags: str) -> list[str]:
        command = [sys.executable, changed_areas.__file__, *flags]
        return subprocess.run(command, input=files, capture_output=True, text=True, check=True).stdout.splitlines()

    def test_a_draft_leaves_out_what_takes_long(self) -> None:
        def lines(*needed: str) -> list[str]:
            return [f"{area}={'true' if area in needed else 'false'}" for area in RULES["areas"]]

        self.assertEqual(self.said("ui/src/App.tsx\n"), lines("capabilities", "ui", "website", "assurance"))
        self.assertEqual(self.said("ui/src/App.tsx\n", "--short"), lines("capabilities", "assurance"))
        self.assertEqual(self.said("new/file\n", "--short"), lines("docs", "capabilities", "assurance", "scripts", "sccg"))
        self.assertEqual(self.said("", "--all"), lines(*RULES["areas"]))


class Interface(unittest.TestCase):
    """The required check's own script, as ci.yml has it."""

    def test_it_passes_only_when_the_browser_jobs_passed_or_were_not_needed(self) -> None:
        workflow = (changed_areas.RULES.parent / "workflows" / "ci.yml").read_text(encoding="utf-8")
        job = workflow.split("\n  interface:\n", 1)[1]
        script = textwrap.dedent(job.split("        run: |\n", 1)[1].split("\n\n", 1)[0])
        self.assertIn("esac", script)
        # short, changed areas, interface changed, core, browser jobs
        for passes, *said in [
            (True, "false", "success", "true", "success", "success"),
            (True, "false", "success", "false", "skipped", "skipped"),
            (False, "true", "success", "true", "success", "success"),
            (False, "true", "success", "false", "skipped", "skipped"),
            (False, "", "success", "false", "skipped", "skipped"),
            (False, "false", "success", "true", "failure", "skipped"),
            (False, "false", "success", "true", "success", "skipped"),
            (False, "false", "success", "true", "success", "failure"),
            (False, "false", "success", "true", "success", "cancelled"),
            (False, "false", "success", "", "skipped", "skipped"),
            (False, "false", "failure", "", "skipped", "skipped"),
            (False, "false", "failure", "false", "skipped", "skipped"),
            (False, "false", "failure", "true", "success", "success"),
            (False, "false", "success", "true", "cancelled", "success"),
            (False, "false", "success", "false", "skipped", "failure"),
        ]:
            with self.subTest(said):
                env = {**os.environ, **dict(zip(["SHORT", "CHANGES", "CHANGED", "WASM", "UI"], said))}
                done = subprocess.run(["sh", "-e", "-c", script], env=env, capture_output=True, check=False)
                self.assertEqual(done.returncode == 0, passes)


if __name__ == "__main__":
    unittest.main()
