"""What is sent to Codex, and who pays (docs/engineering/review.md)."""

import contextlib
import io
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import codex_review
from codex_review import LARGEST, LARGEST_FILE, addition_problems, command, environment, is_subscription, line_of, model_of, newest, parts_of, prompt, review_of, without_git


class CodexReview(unittest.TestCase):
    def test_only_the_subscription_pays(self):
        self.assertTrue(is_subscription("Logged in using ChatGPT\n"))
        self.assertTrue(is_subscription("Logged in using ChatGPT\r\n"))
        for other in ("", "Not logged in", "Logged in using an API key - sk-***", "Logged in using ChatGPT and an API key", "Not Logged in using ChatGPT", "Logged in using ChatGPT\nLogged in using an API key - sk-***", "Logged in using ChatGPT\nAuthentication source: OPENAI_API_KEY"):
            self.assertFalse(is_subscription(other), other)

    def test_no_key_and_no_other_place_reaches_codex(self):
        kept = {"PATH": "p", "HOME": "h", "USERPROFILE": "u"}
        given = {**kept, "OPENAI_API_KEY": "k", "openai_base_url": "b", "CODEX_API_KEY": "k", "CODEX_ACCESS_TOKEN": "t", "CODEX_HOME": "c", "MY_OPENAI_API_KEY": "k", "GITHUB_TOKEN": "t", "HTTPS_PROXY": "p"}
        self.assertEqual(environment(given), kept)

    def test_codex_is_told_what_it_may_not(self):
        parts = command("codex", "folder", "answer")
        # Named here again, so that one taken off the script's list is missed.
        for tool in ("shell_tool", "unified_exec", "apps", "browser_use", "browser_use_external", "computer_use", "plugins", "image_generation", "view_image", "tool_suggest", "multi_agent", "hooks"):
            self.assertEqual(parts[parts.index(tool) - 1], "--disable", tool)
        for setting in (f'model="{codex_review.MODEL}"', "include_environment_context=false", "skills.include_instructions=false", "project_doc_max_bytes=0", 'approval_policy="never"', 'model_provider="openai"', 'forced_login_method="chatgpt"'):
            self.assertEqual(parts[parts.index(setting) - 1], "--config", setting)
        for option, value in (("--sandbox", "read-only"), ("--web-search", "disabled"), ("--cd", "folder")):
            self.assertEqual(parts[parts.index(option) + 1], value)
        for option in ("--ignore-user-config", "--ephemeral", "--no-subagents"):
            self.assertIn(option, parts)

    def test_what_codex_would_add_of_this_computer_stops_it(self):
        def rendered(*texts, tools=("exec",), nested="apply_patch"):
            described = [{"name": name, "description": f"words\n### `{nested}`\nmore"} for name in tools]
            return json.dumps([{"type": "additional_tools", "tools": [{"name": "functions", "tools": described}]}, {"type": "message", "content": [{"type": "input_text", "text": text} for text in texts]}])

        def problems(here, elsewhere):
            return addition_problems(here, elsewhere, ["C:\\Users\\someone", "THE-LAPTOP"])

        plain = rendered("You are Codex")
        self.assertEqual(problems(plain, plain), [])
        self.assertEqual(problems(rendered("You are Codex", "<tools>the user's servers</tools>"), plain), [])
        for text in ("<skills_instructions>a skill", "always answer in verse"):
            self.assertIn("of this computer", problems(rendered("You are Codex", text), plain)[0])
        self.assertEqual(problems(rendered("You are Codex, and more"), rendered("You are Codex, and")), [])
        self.assertIn("names this computer", problems(rendered("You are Codex, in C:/Users/someone"), plain)[0])
        self.assertIn("names this computer", problems(rendered("You are Codex", nested="exec`\n on the-laptop `"), plain)[-1])
        self.assertIn("a tool not known", problems(rendered("You are Codex", tools=("exec", "read_file")), plain)[0])
        for text in ("in C:/Users/someone/a", "in c:\\users\\someone\\a", "on The-Laptop", "<environment_context>"):
            self.assertIn("names this computer", problems(rendered(text), rendered(text))[0])
        for other in (rendered("You are Codex", tools=("exec", "shell")), rendered("You are Codex", nested="exec_command")):
            self.assertIn("a tool not known", problems(other, other)[0])

    def test_the_newest_extension_is_taken(self):
        paths = [Path(f"openai.chatgpt-{version}-win32-x64/bin/windows-x86_64/codex.exe") for version in ("26.1218.9", "26.1218.51550", "26.999.60000")]
        self.assertEqual(newest(paths), paths[1])
        self.assertIsNone(newest([]))

    def test_the_change_and_its_files_are_sent(self):
        sent = prompt("why", "+two", {"a.rs": "one\ntwo", "big.rs": "x" * (LARGEST_FILE + 1)})
        for part in ("why", "+two", "===== a.rs =====\n1\tone\n2\ttwo", "big.rs: too large to be given whole"):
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
        subprocess.run(["git", "-c", "user.name=a", "-c", "user.email=a@example.com", "-c", "core.autocrlf=false", "-c", "commit.gpgsign=false", *arguments], cwd=self.root, env=without_git(dict(os.environ)), check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def commit(self, files, message):
        for path, data in files.items():
            if data is None:
                (self.root / path).unlink()
                continue
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            (self.root / path).write_bytes(data if isinstance(data, bytes) else data.encode())
        self.git("add", "--all")
        self.git("commit", "--quiet", "--message", message)
        return line_of("rev-parse", "HEAD", root=self.root)

    def sent(self, commit):
        said = io.StringIO()
        with contextlib.redirect_stderr(said):
            return review_of(self.base, commit, root=self.root), said.getvalue()

    def test_a_text_git_shows_no_change_of_is_sent(self):
        self.base = self.commit({"gone.rs": "fn gone() {}\n", "big.rs": "x\n" * LARGEST_FILE}, "before")
        sent, _ = self.sent(self.commit({".gitattributes": "*.rs -diff\n", "a.rs": "fn changed() {}\n", "gone.rs": None, "big.rs": "x\n" * LARGEST_FILE + "fn grown() {}\n"}, "second"))
        for part in ("1\tfn changed() {}", "-fn gone() {}", "+fn grown() {}"):
            self.assertIn(part, sent)

    def test_what_is_not_text_is_named_and_not_sent(self):
        sent, said = self.sent(self.commit({"a.txt": b"private caf\xe9\n", "b.bin": b"\0private", "a.rs": "fn b() {}\n"}, "bytes"))
        self.assertNotIn("private", sent)
        self.assertIn("(not text, before the change or after it): a.txt, b.bin", sent)
        self.assertIn("a.txt, b.bin", said)

    def test_a_file_that_became_a_folder_brings_nothing_with_it(self):
        self.base = self.commit({"data": "words\n"}, "a file")
        sent, _ = self.sent(self.commit({"data": None, "data/b.bin": b"\0private", "data/pnpm-lock.yaml": "locked\n"}, "a folder"))
        self.assertIn("-words", sent)
        for part in ("private", "locked"):
            self.assertNotIn(part, sent)

    def test_the_largest_files_give_way_and_the_change_does_not(self):
        names = [f"f{number}.rs" for number in range(6)]
        self.base = self.commit({name: "x\n" * 39_000 for name in names}, "six")
        sent, said = self.sent(self.commit({name: "x\n" * 39_000 + f"fn {name[:2]}() {{}}\n" for name in names}, "all"))
        self.assertLessEqual(len(sent), LARGEST)
        self.assertIn("Sent as its change alone", said)
        for name in names:
            self.assertIn(f"+fn {name[:2]}() {{}}", sent)
        self.assertIn("too large to be given whole", sent)

    def test_the_side_that_is_text_is_read(self):
        self.base = self.commit({"a.py": b"\0private", "b.py": "gone()\n"}, "before")
        sent, _ = self.sent(self.commit({"a.py": "now()\n", "b.py": b"\0private"}, "after"))
        self.assertIn("1\tnow()", sent)
        self.assertIn("-gone()", sent)
        self.assertNotIn("private", sent)

    def test_only_a_lock_file_is_taken_for_one(self):
        sent, _ = self.sent(self.commit({".github/workflows/check-pnpm-lock.yaml": "permissions\n", "ui/pnpm-lock.yaml": "locked\n", "pnpm-lock.yaml": "locked\n"}, "names"))
        self.assertIn("1\tpermissions", sent)
        self.assertNotIn("+locked", sent)

    def test_a_change_about_as_large_as_a_review_fits_or_is_refused(self):
        room = LARGEST - len(prompt("one", "", {}))
        ends = []
        for more in range(-280, 0, 40):
            files = {"a.rs": "x" * (room + more)}
            with mock.patch.object(codex_review, "entry", lambda commit, path, _root: ("100644", commit, files[path].encode() if commit == "after" else b"")), mock.patch.object(codex_review, "paths_of", lambda *_, root: ["a.rs"]), mock.patch.object(codex_review, "change_of", lambda *_: files["a.rs"]), mock.patch.object(codex_review, "git", lambda *_, root: b"one"):
                try:
                    with contextlib.redirect_stderr(io.StringIO()):
                        ends.append(len(review_of("before", "after", root=self.root)) <= LARGEST)
                except SystemExit:
                    ends.append("refused")
        self.assertEqual(set(ends), {True, "refused"})

    def test_nothing_to_read_is_no_review(self):
        for files in ({"a.bin": b"\0"}, {"Cargo.lock": "locked\n"}):
            with self.assertRaises(SystemExit):
                self.sent(self.commit(files, "nothing"))
            self.base = line_of("rev-parse", "HEAD", root=self.root)

    def test_no_address_of_a_message_is_sent(self):
        message = "Why it changes a@1.2.3\n\nAsked by someone@example.com, two@buildhost, c@123example.com and d@1.2.3.example.com or e@[192.0.2.1].\n\nSigned-off-by: A Name <a@example.com>\nCo-authored-by: B <b@example.com>"
        sent, _ = self.sent(self.commit({"a.rs": "fn b() {}\n"}, message))
        self.assertIn("Why it changes a@1.2.3", sent)
        for part in ("example.com", "A Name", "buildhost", "192.0.2.1"):
            self.assertNotIn(part, sent)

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

    def parts(self, commit, *named, looked_for="security"):
        said = io.StringIO()
        with contextlib.redirect_stderr(said):
            return parts_of(commit, looked_for, list(named), root=self.root), said.getvalue()

    def test_the_parts_named_are_sent_whole_and_no_others(self):
        lines = [f"line {number} " + "x" * 90 for number in range(1, LARGEST_FILE // 100 + 2)]
        commit = self.commit({"in/a.rs": "fn a() {}\nfn b() {}\n", "in/large.rs": "\n".join(lines), "in/c.bin": b"\0private", "in/pnpm-lock.yaml": "locked\n", "inner.rs": "private\n"}, "parts")
        sent, said = self.parts(commit, "in\\")
        for part in ("weaknesses", "===== in/a.rs =====\n1\tfn a() {}\n2\tfn b() {}", "\n".join(f"{number}\t{line}" for number, line in enumerate(lines, 1)) + "\n"):
            self.assertIn(part, sent)
        for part in ("private", "locked", "mistakes a user would meet"):
            self.assertNotIn(part, sent)
        for name in ("in/c.bin", "in/pnpm-lock.yaml"):
            self.assertIn(name, said)
        self.assertIn("mistakes a user would meet", self.parts(commit, "a.rs", looked_for="bugs")[0])

    def test_a_part_that_cannot_be_sent_whole_stops_it(self):
        commit = self.commit({"large.rs": "x" * LARGEST, "Cargo.lock": "locked\n"}, "large")
        for named in (["large.rs"], ["a.rs", "not_there.rs"], ["Cargo.lock"], ["a.*"]):
            with self.assertRaises(SystemExit, msg=named):
                self.parts(commit, *named)
        # In a repository small enough to be sent.
        for named in ([""], ["/"], ["a.rs", "\\"]):
            with self.assertRaises(SystemExit, msg=named):
                self.parts(self.base, *named)

    def test_a_link_is_not_taken_for_the_code_it_leads_to(self):
        (self.root / "to").write_bytes(b"../elsewhere.rs")
        self.git("update-index", "--add", "--cacheinfo", f"120000,{line_of('hash-object', '-w', 'to', root=self.root)},link.rs")
        self.git("commit", "--quiet", "--message", "a link")
        sent, said = self.parts(line_of("rev-parse", "HEAD", root=self.root), "a.rs", "link.rs")
        self.assertNotIn("elsewhere", sent)
        self.assertIn("link.rs", said)

    def test_no_file_is_fetched_after_the_one_that_is_too_much(self):
        commit = self.commit({"in/a.rs": "x" * LARGEST, "in/b.rs": "x\n"}, "large first")
        read = []
        with mock.patch.object(codex_review, "entry", lambda _commit, path, _root: read.append(path) or ("100644", "", b"x" * LARGEST)), self.assertRaises(SystemExit):
            self.parts(commit, "in")
        self.assertEqual(read, ["in/a.rs"])

    def test_only_what_is_public_is_sent_and_parts_are_of_its_main(self):
        self.assertEqual(codex_review.PUBLIC, "https://github.com/lasrod/assurance-forge.git")
        with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
            here = Path(folder) / "here"
            subprocess.run(["git", "clone", "--quiet", str(self.root), str(here)], env=without_git(dict(os.environ)), check=True, stderr=subprocess.DEVNULL)
            self.git("checkout", "--quiet", "-b", "other")
            other = self.commit({"a.rs": "fn of_the_branch() {}\n"}, "a branch, checked out")
            public, self.root = self.root, here
            not_pushed = self.commit({"a.rs": "fn not_public() {}\n"}, "not pushed")
            with mock.patch.object(codex_review, "PUBLIC", str(public)), mock.patch.object(codex_review, "ROOT", here), contextlib.redirect_stderr(io.StringIO()):
                commit, sent = codex_review.parts_from_github("bugs", ["a.rs"])
                self.assertEqual(commit, self.base)
                self.assertIn("1\tfn a() {}", sent)
                commit, sent = codex_review.from_github(other)
                self.assertEqual(commit, other)
                self.assertIn("+fn of_the_branch() {}", sent)
                for named in (None, not_pushed):
                    with self.assertRaisesRegex(SystemExit, "not on GitHub"):
                        codex_review.from_github(named)


class WhatIsAskedFor(unittest.TestCase):
    def test_the_model_is_read_where_codex_names_it_and_nowhere_else(self):
        header = "OpenAI Codex v1\n--------\nworkdir: a\nmodel: gpt-1\nprovider: openai\n--------\n"
        self.assertEqual(model_of(f"a warning\n{header}user\nmodel: other\n"), "gpt-1")
        for log in ("", "user\nmodel: other\n", header.replace("model: gpt-1\n", "") + "user\nmodel: other\n--------\n"):
            self.assertEqual(model_of(log), "a model it did not name", log)

    def test_a_review_of_parts_says_what_to_look_for_and_where(self):
        for arguments in (["--read"], ["--read", "security"], ["--read", "style", "a.rs"], ["--read", "bugs", "--other"], ["a", "b"]):
            with mock.patch.object(codex_review, "public_copy", side_effect=AssertionError), contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(codex_review.main(arguments), 2, arguments)


class WhoIsAsked(unittest.TestCase):
    def asked(self, status, rendered, arguments=()):
        """What is done with Codex, when its login is `status` and it adds `rendered`; `calls`, `given` and `said` keep the rest."""
        self.calls = calls = []
        self.given = None
        output = io.TextIOWrapper(io.BytesIO(), encoding="utf-8", write_through=True)

        def run(parts, **more):
            calls.append(parts)
            if parts[1:3] == ["login", "status"]:
                return subprocess.CompletedProcess(parts, 0, status.encode())
            if parts[1] == "debug":
                return subprocess.CompletedProcess(parts, 0, rendered.encode())
            self.given = more["input"].decode()
            Path(parts[parts.index("--output-last-message") + 1]).write_text("a review", encoding="utf-8")
            return subprocess.CompletedProcess(parts, 0, b"--------\nmodel: gpt-1\n--------\ntokens used 5\ntokens used\n1,234")

        with (
            mock.patch.object(codex_review, "from_github", return_value=("0" * 40, "the change")),
            mock.patch.object(codex_review, "parts_from_github", side_effect=lambda *asked: ("1" * 40, f"the parts {asked}")),
            mock.patch.object(codex_review, "find_codex", return_value="codex"),
            mock.patch.object(codex_review.subprocess, "run", run),
            mock.patch.object(codex_review.sys, "stdout", output),
            contextlib.redirect_stderr(io.StringIO()),
            contextlib.suppress(SystemExit),
        ):
            codex_review.main(list(arguments))
        self.said = output.buffer.getvalue().decode()
        return [parts[1] for parts in calls]

    def test_nothing_is_sent_but_on_the_subscription_and_without_the_computer(self):
        plain = json.dumps([{"type": "message", "content": [{"text": "You are Codex, an agent"}]}])
        paid = "Logged in using ChatGPT\n"
        self.assertEqual(self.asked(paid, plain), ["login", "debug", "debug", "exec"])
        self.assertEqual(self.asked("Logged in using an API key - sk-***\n", plain), ["login"])
        self.assertEqual(self.asked("Not logged in\n", plain), ["login"])
        self.assertNotIn("exec", self.asked(paid, plain.replace("an agent", "<environment_context>")))
        for looked_for in ("security", "bugs"):
            self.assertEqual(self.asked(paid, plain, ["--read", looked_for, "a", "b"])[-1], "exec")
            self.assertEqual(self.given, f"the parts {(looked_for, ['a', 'b'])}")
            self.assertIn(f"a review\n\n({'1' * 40}, gpt-1, 1,234 tokens)", self.said.replace("\r", ""))
            # What Codex would add is asked of the model that reviews.
            for parts in self.calls[1:]:
                self.assertIn(f'model="{codex_review.MODEL}"', parts)
        self.assertEqual(self.asked(paid, plain, ["--dry-run", "--read", "bugs", "a"]), [])
        self.assertIn("the parts", self.said)


if __name__ == "__main__":
    unittest.main()
