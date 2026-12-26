"""What is sent to Codex, and who pays (docs/engineering/review.md)."""

import contextlib
import io
import subprocess
import tempfile
import unittest
from pathlib import Path

from codex_review import LARGEST_FILE, command, environment, is_public, is_subscription, line_of, newest, prompt, review_of


class CodexReview(unittest.TestCase):
    def test_only_the_subscription_pays(self):
        self.assertTrue(is_subscription("Logged in using ChatGPT\n"))
        self.assertTrue(is_subscription("WARNING: a word before\r\nLogged in using ChatGPT\r\n"))
        for other in ("", "Not logged in", "Logged in using an API key - sk-***", "Logged in using ChatGPT and an API key", "Not Logged in using ChatGPT", "Logged in using ChatGPT\nLogged in using an API key - sk-***", "Logged in using ChatGPT\nLogged in using ChatGPT"):
            self.assertFalse(is_subscription(other), other)

    def test_no_key_and_no_other_place_reaches_codex(self):
        kept = {"PATH": "p", "HOME": "h", "USERPROFILE": "u"}
        given = {**kept, "OPENAI_API_KEY": "k", "openai_base_url": "b", "CODEX_API_KEY": "k", "CODEX_ACCESS_TOKEN": "t", "AZURE_OPENAI_API_KEY": "k"}
        self.assertEqual(environment(given), kept)

    def test_codex_is_given_no_tool(self):
        parts = command("codex", "folder", "answer")
        # Named here again, so that one taken off the script's list is missed.
        for tool in ("shell_tool", "unified_exec", "apps", "browser_use", "browser_use_external", "computer_use", "plugins", "view_image", "hooks"):
            self.assertEqual(parts[parts.index(tool) - 1], "--disable")
        for option, value in (("--sandbox", "read-only"), ("--web-search", "disabled"), ("--cd", "folder")):
            self.assertEqual(parts[parts.index(option) + 1], value)
        self.assertIn("--ignore-user-config", parts)
        self.assertIn('model_provider="openai"', parts)
        self.assertIn('forced_login_method="chatgpt"', parts)

    def test_the_newest_extension_is_taken(self):
        paths = [Path(f"openai.chatgpt-{version}-win32-x64/bin/windows-x86_64/codex.exe") for version in ("26.1218.9", "26.1218.51550", "26.999.60000")]
        self.assertEqual(newest(paths), paths[1])
        self.assertIsNone(newest([]))

    def test_the_change_and_its_files_are_sent(self):
        sent = prompt("why", "+two", {"a.rs": b"one\ntwo", "big.rs": b"x" * (LARGEST_FILE + 1), "a.png": b"\0"})
        for part in ("why", "+two", "===== a.rs =====\n1\tone\n2\ttwo", "big.rs: too large to be given whole", "a.png: not text"):
            self.assertIn(part, sent)
        self.assertNotIn("xxx", sent)


class WhatIsSent(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.git("init", "--quiet", "--initial-branch=main")
        self.base = self.commit({"a.rs": "fn a() {}\n"}, "first")

    def git(self, *arguments):
        subprocess.run(["git", "-c", "user.name=a", "-c", "user.email=a@example.com", "-c", "core.autocrlf=false", "-c", "commit.gpgsign=false", *arguments], cwd=self.root, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def commit(self, files, message):
        for path, text in files.items():
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            (self.root / path).write_text(text, encoding="utf-8", newline="\n")
        self.git("add", "--all")
        self.git("commit", "--quiet", "--message", message)
        return line_of("rev-parse", "HEAD", root=self.root)

    def sent(self, commit):
        said = io.StringIO()
        with contextlib.redirect_stderr(said):
            return review_of(self.base, commit, root=self.root), said.getvalue()

    def test_a_text_git_shows_no_change_of_is_sent(self):
        sent, _ = self.sent(self.commit({".gitattributes": "*.rs -diff\n", "a.rs": "fn changed() {}\n"}, "second"))
        self.assertIn("1\tfn changed() {}", sent)

    def test_any_name_is_read(self):
        names = ("\u65e5\u672c \u8a9e.md", "a[1].md", "a b.md")
        sent, _ = self.sent(self.commit(dict.fromkeys(names, "words\n"), "names"))
        for name in names:
            self.assertIn(f"===== {name} =====\n1\twords", sent)

    def test_what_is_left_out_is_said(self):
        sent, said = self.sent(self.commit({"Cargo.lock": "locked\n", "a.rs": "fn b() {}\n"}, "lock"))
        self.assertNotIn("locked", sent)
        self.assertIn("not given to you (made from other files, or recorded): Cargo.lock", sent)
        self.assertIn("Cargo.lock", said)

    def test_a_local_replacement_is_not_sent(self):
        public = self.commit({"a.rs": "fn public() {}\n"}, "public")
        private = self.commit({"a.rs": "fn private() {}\n"}, "private")
        self.git("replace", public, private)
        sent, _ = self.sent(public)
        self.assertIn("fn public", sent)
        self.assertNotIn("private", sent)

    def test_only_what_a_public_branch_has_is_public(self):
        pushed = self.commit({"a.rs": "fn pushed() {}\n"}, "pushed")
        ahead = self.commit({"a.rs": "fn ahead() {}\n"}, "ahead")
        self.assertTrue(is_public(self.base, {"feature": pushed}, root=self.root))
        self.assertTrue(is_public(pushed, {"feature": pushed}, root=self.root))
        for branches in ({"feature": pushed}, {}, {"feature": "0" * 40}):
            self.assertFalse(is_public(ahead, branches, root=self.root))


if __name__ == "__main__":
    unittest.main()
