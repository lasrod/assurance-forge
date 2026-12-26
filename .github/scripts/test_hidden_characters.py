"""The characters and the files the repository may hold (RL8)."""

import hashlib
import unittest

from hidden_characters import FILE, PROGRAM, SUBMODULE, listed_files, problems_of, text_problems


class Characters(unittest.TestCase):
    def test_what_our_texts_are_written_with_is_let_through(self):
        for text in (
            "let a = 1;\n\tb();\n",
            "Br\u00e4nnstr\u00f6m \u00a7 2.1 \u2013 \u201cso\u201d \u2026 3 \u2212 1, File \u25b8 Open, \u2318O",
            "T\u014dky\u014d, \u0141\u00f3d\u017a \u2264 5 \u20ac",
            "\u251c\u2500\u2500 src\n\u2514\u2500\u2500 a",
            "\u5b89\u5168\u6027\u3092\u78ba\u8a8d\u3059\u308b\uff08\u4f8b\uff09\u3001\u30e6\u30fc\u30b6\u30fc\u3002",
        ):
            self.assertEqual(text_problems(text), [], ascii(text))

    def test_what_is_not_shown_or_looks_like_another_is_refused(self):
        for name, character in {
            "turns the text around": "\u202e",
            "isolates it": "\u2066",
            "a mark of direction": "\u200f",
            "a space without width": "\u200b",
            "a joiner": "\u200d",
            "a byte order mark": "\ufeff",
            "a soft hyphen": "\u00ad",
            "a space that is not one": "\u00a0",
            "a wide space": "\u3000",
            "a line's end that is none in git": "\u2028",
            "a carriage return": "\r",
            "a terminal's escape": "\x1b",
            "a backspace": "\x08",
            "a control of the second set": "\x9b",
            "a Hangul filler, a letter to JavaScript": "\u3164",
            "a variation selector": "\ufe0f",
            "one that can carry a byte": "\U000e0100",
            "a tag character": "\U000e0041",
            "a private one": "\ue000",
            "a combining mark": "\u0301",
            "the Cyrillic a": "\u0430",
            "the Greek question mark": "\u037e",
            "the Greek omicron": "\u03bf",
            "a dotless i": "\u0131",
            "a full-width letter": "\uff41",
            "a long s": "\u017f",
            "the ideographic zero": "\u3007",
            "a mathematical letter": "\U0001d41a",
            "a letter of a Roman numeral": "\u2170",
            "a division slash": "\u2215",
            "a letter like an exclamation mark": "\u01c3",
        }.items():
            self.assertEqual(len(text_problems(f"a{character}b")), 1, name)

    def test_a_problem_names_the_line_and_the_character(self):
        self.assertEqual(text_problems("one\ntwo \u202e\n"), ["line 2: U+202E RIGHT-TO-LEFT OVERRIDE"])

    def test_code_out_of_sight_is_refused(self):
        self.assertEqual(text_problems("a" + " " * 60 + "// b\n\t\t\tc" + " " * 200), [])
        for line in ("// a" + " " * 100 + "run()", "ok();" + "\t" * 30 + "run()", " " * 300 + "run()", "a \t" * 1 + " \t" * 40 + "b"):
            self.assertIn("out of sight", text_problems(line)[0], repr(line))


class Files(unittest.TestCase):
    PICTURE = b"\x89PNG\r\n\x1a\n\0"

    def test_a_file_that_is_not_text_is_the_one_listed(self):
        listed = {"a.png": hashlib.sha256(self.PICTURE).hexdigest()}
        self.assertEqual(problems_of([(FILE, "a.png", self.PICTURE)], listed), [])
        self.assertIn("not text", problems_of([(FILE, "a.png", self.PICTURE)], {})[0])
        self.assertIn("not the file listed", problems_of([(FILE, "a.png", self.PICTURE + b"x")], listed)[0])
        self.assertIn("not a file of the repository", problems_of([], listed)[0])

    def test_a_text_is_not_let_through_by_listing_it(self):
        for path, data in (("ui/a.ts", "a\u202e".encode()), (".gitattributes", b"*.ts -diff")):
            problems = problems_of([(FILE, path, data)], {path: hashlib.sha256(data).hexdigest()})
            self.assertIn("but it is text", problems[0])
            self.assertEqual(len(problems), 2, path)

    def test_a_text_whose_changes_git_does_not_show_is_listed(self):
        data = b"%PDF-1.4 all plain"
        for path in ("evidence.pdf", "evidence.PDF"):
            self.assertIn("not shown by git", problems_of([(FILE, path, data)], {})[0])
            self.assertEqual(problems_of([(FILE, path, data)], {path: hashlib.sha256(data).hexdigest()}), [])

    def test_a_text_in_another_encoding_is_not_text(self):
        for data in ("a\u202e".encode("utf-16"), b"caf\xe9", b"\xc0\xaf"):
            self.assertIn("not text", problems_of([(FILE, "a.txt", data)], {})[0])

    def test_links_and_names_that_mislead_are_refused(self):
        self.assertIn("not a plain file", problems_of([("120000", "a", b"/etc/passwd")], {})[0])
        self.assertIn("a name", problems_of([(FILE, "a\u202etxt.exe", b"")], {})[0])
        self.assertIn("a name", problems_of([(SUBMODULE, "ex\u0430mples", b"")], {})[0])
        self.assertEqual(problems_of([(PROGRAM, "ui/a (1).sh", b"echo\n"), (SUBMODULE, "examples", b"")], {}), [])

    def test_git_is_told_nothing_that_changes_or_hides_a_file(self):
        good = "# words\n* text=auto eol=lf\n\n*.sacm text eol=lf\ntestdata/** text eol=lf\n*.png binary\n"
        self.assertEqual(problems_of([(FILE, ".gitattributes", good.encode())], {}), [])
        for line in (
            "a.mjs working-tree-encoding=GBK",
            "*.exe filter=lfs",
            "*.md -diff",
            "*.md binary",
            "*.md text eol=lf -diff",
            "[attr]text filter=x",
            "*.ts ident",
            "*.rs linguist-generated",
        ):
            self.assertIn("not an attribute", problems_of([(FILE, ".gitattributes", line.encode())], {})[0], line)
        self.assertIn("only the one", problems_of([(FILE, "ui/.gitattributes", b"")], {})[0])
        self.assertIn("only the one", problems_of([(FILE, ".GitAttributes", b"")], {})[0])

    def test_what_git_is_told_is_text_even_when_listed(self):
        data = b"*.ts -diff\n# \xff\n"
        for path in (".gitattributes", "ui/.gitattributes"):
            problems = problems_of([(FILE, path, data)], {path: hashlib.sha256(data).hexdigest()})
            self.assertTrue(any("must be text" in problem for problem in problems), path)

    def test_a_listed_file_that_became_a_submodule_is_no_longer_listed(self):
        self.assertIn("not a file of the repository", problems_of([(SUBMODULE, "a.png", b"")], {"a.png": "0" * 64})[0])

    def test_the_list_is_read_strictly(self):
        digest = "0" * 64
        self.assertEqual(listed_files(f"{digest}  a b.png\n"), ({"a b.png": digest}, []))
        for text in (f"{digest} a.png\n", f"{digest}  a.png\n{digest}  a.png\n", "# a comment\n", "\n"):
            self.assertEqual(len(listed_files(text)[1]), 1, text)


if __name__ == "__main__":
    unittest.main()
