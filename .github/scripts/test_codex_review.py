"""What is sent to Codex, and who pays (docs/engineering/review.md)."""

import unittest
from pathlib import Path

from codex_review import LARGEST_FILE, REPOSITORY, TOOLS, command, environment, is_subscription, newest, prompt


class CodexReview(unittest.TestCase):
    def test_only_the_subscription_pays(self):
        self.assertTrue(is_subscription("Logged in using ChatGPT\n"))
        self.assertTrue(is_subscription("WARNING: a word before\r\nLogged in using ChatGPT\r\n"))
        for other in ("", "Not logged in", "Logged in using an API key - sk-***", "Logged in using ChatGPT and an API key", "Not Logged in using ChatGPT"):
            self.assertFalse(is_subscription(other), other)

    def test_no_key_and_no_other_place_reaches_codex(self):
        kept = {"PATH": "p", "HOME": "h", "USERPROFILE": "u"}
        given = {**kept, "OPENAI_API_KEY": "k", "openai_base_url": "b", "CODEX_API_KEY": "k", "CODEX_ACCESS_TOKEN": "t", "AZURE_OPENAI_API_KEY": "k"}
        self.assertEqual(environment(given), kept)

    def test_codex_is_given_no_tool(self):
        parts = command("codex", "folder", "answer")
        for tool in TOOLS:
            self.assertEqual(parts[parts.index(tool) - 1], "--disable")
        for option, value in (("--sandbox", "read-only"), ("--web-search", "disabled"), ("--cd", "folder")):
            self.assertEqual(parts[parts.index(option) + 1], value)
        self.assertIn("--ignore-user-config", parts)
        self.assertIn('model_provider="openai"', parts)

    def test_only_the_public_repository_is_sent(self):
        for ours in ("https://github.com/lasrod/assurance-forge.git", "https://github.com/lasrod/assurance-forge", "git@github.com:lasrod/assurance-forge.git"):
            self.assertTrue(REPOSITORY.fullmatch(ours), ours)
        for other in ("https://github.com/lasrod/assurance-forge-other.git", "https://github.com/someone/assurance-forge", "C:/a/assurance-forge", ""):
            self.assertFalse(REPOSITORY.fullmatch(other), other)

    def test_the_newest_extension_is_taken(self):
        paths = [Path(f"openai.chatgpt-{version}-win32-x64/bin/windows-x86_64/codex.exe") for version in ("26.1218.9", "26.1218.51550", "26.999.60000")]
        self.assertEqual(newest(paths), paths[1])
        self.assertIsNone(newest([]))

    def test_the_change_and_its_files_are_sent(self):
        sent = prompt("why", "+two", {"a.rs": "one\ntwo", "big.rs": "x" * (LARGEST_FILE + 1)})
        for part in ("why", "+two", "===== a.rs =====\n1\tone\n2\ttwo", "big.rs: too large to be given whole"):
            self.assertIn(part, sent)
        self.assertNotIn("xxx", sent)


if __name__ == "__main__":
    unittest.main()
