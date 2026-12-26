"""Every character in the repository's files is one a reader sees for what it is,
and every file that is not text is one we know (RL8 of
docs/security/threat-model.md).

Code can hold characters that are not shown, that turn the text around them, or
that look like another letter: it then does something else than it seems to do,
to a person and to an agent. So only the characters below may be written. Any
other is written as an escape (`\\u202E`), which can be read. A file that is
not text cannot be read at all, so each is listed with its SHA-256.

    python .github/scripts/hidden_characters.py           # the check
    python .github/scripts/hidden_characters.py --write   # list the files that are not text again

What git has in its index is read, not the files on the disk. The submodules
are other repositories, pinned to a commit, and are not read. Japanese and
accented letters are let through wherever they are, in code too. A sign that is
plain to see and missing below may be added.

Its tests: `python -m unittest discover -s .github/scripts`.
"""

from __future__ import annotations

import hashlib
import re
import subprocess
import sys
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LISTED = ".github/binary-files.txt"

# What may be written, and nothing else. A character is added here when a text
# needs it, never one that is not shown or that looks like an ASCII letter.
RANGES = (
    (0x20, 0x7E),  # printable ASCII
    (0xC0, 0x130),  # accented Latin letters, with the signs for times and divided by
    (0x134, 0x137),  # more of them, without the dotless i, ligatures and what looks like two letters
    (0x139, 0x13E),
    (0x141, 0x148),
    (0x14A, 0x17E),
    (0x3041, 0x3096),  # hiragana
    (0x309D, 0x309E),  # its iteration marks
    (0x30A1, 0x30FE),  # katakana, with its middle dot and long sound
    (0x4E00, 0x9FFF),  # kanji
)
SYMBOLS = (
    "\n\t"
    "\u00a3\u00a7\u00a9\u00ab\u00ae\u00b0\u00b1\u00b2\u00b3\u00b7\u00b9\u00bb"  # pound, section, copyright, registered, degree, superscripts, quotation marks
    "\u2022\u20ac\u2122"  # bullet, euro, trade mark
    "\u2012\u2013\u2014\u2018\u2019\u201c\u201d\u2020\u2026\u203a"  # dashes, quotation marks, dagger, ellipsis
    "\u2190\u2191\u2192\u2193\u2194\u21aa\u21d2\u21e7"  # arrows
    "\u2212\u221a\u221e\u2248\u2260\u2264\u2265\u22ef"  # minus, root, infinity, comparisons, dots
    "\u2318\u2325"  # the Mac's keys
    "\u2500\u2502\u250c\u2510\u2514\u2518\u251c\u2524\u252c\u2534\u253c"  # lines of a tree or a table
    "\u25b8\u25be\u25c6\u25cf\u2713\u2714"  # triangles, diamond, circle, check marks
    "\u3001\u3002\u3005\u3006"  # Japanese punctuation and signs
    "\u3008\u3009\u300a\u300b\u300c\u300d\u300e\u300f\u3010\u3011\u3014\u3015\u301c"  # Japanese brackets, wave dash
    "\uff01\uff05\uff06\uff08\uff09\uff0b\uff0c\uff0f\uff1a\uff1b\uff1c\uff1d\uff1e\uff1f\uff3b\uff3d\uff5e"  # full-width punctuation
)
CLASS = "".join(f"{re.escape(chr(first))}-{re.escape(chr(last))}" for first, last in RANGES)
OTHER = re.compile(f"[^{CLASS}{re.escape(SYMBOLS)}]")

FILE, PROGRAM, SUBMODULE = "100644", "100755", "160000"
# What git is told to do with the files. Other attributes have it write other
# bytes to the disk than those read here (`working-tree-encoding`, `filter`),
# or show no change of a text (`-diff`).
# Git shows no change of a file whose attribute is `binary`: a file with such an
# ending is listed, whatever is in it.
BINARY = r"\.(?:icns|ico|otf|pdf|png|ttf|woff2?|zip)"
ATTRIBUTES = re.compile(rf"#.*|[\w*./-]+ text(?:=auto)?(?: eol=lf)?|\*{BINARY} binary|")
# Code after so many spaces is out of a reader's sight.
FAR = re.compile(r" {100}(?=\S)")

NAME = re.compile(r"[A-Za-z0-9_.@+()\[\]/ -]+")
ENTRY = re.compile(r"([0-9a-f]{64})  (.+)")


def text_problems(text: str) -> list[str]:
    """The characters of a text that may not be written, by line."""
    problems = []
    for number, line in enumerate(text.split("\n"), 1):
        problems += [
            f"line {number}: U+{ord(other.group()):04X} {unicodedata.name(other.group(), 'a character without a name')}"
            for other in OTHER.finditer(line)
        ]
        if FAR.search(line.expandtabs(4)):
            problems.append(f"line {number}: text after 100 spaces, out of sight")
    return problems


def attribute_problems(path: str, text: str) -> list[str]:
    """The lines of a `.gitattributes` that may have git show or write other than what is in it."""
    if path != ".gitattributes":
        return ["only the one at the repository's root is known"]
    return [f"line {number}: not an attribute known here: {line!a}" for number, line in enumerate(text.split("\n"), 1) if not ATTRIBUTES.fullmatch(line)]


def listed_files(text: str) -> tuple[dict[str, str], list[str]]:
    """The listed files with their SHA-256, and the lines that are not one."""
    listed: dict[str, str] = {}
    problems = []
    for number, line in enumerate(text.splitlines(), 1):
        entry = ENTRY.fullmatch(line)
        if not entry or entry[2] in listed:
            problems.append(f"{LISTED}: line {number}: not a file's SHA-256, two spaces and its path, once")
        else:
            listed[entry[2]] = entry[1]
    return listed, problems


def as_text(data: bytes) -> str | None:
    """The text of a file, or None when it is not text."""
    if b"\0" in data:
        return None
    try:
        return data.decode("utf-8")
    except UnicodeDecodeError:
        return None


def is_to_be_listed(path: str, data: bytes) -> bool:
    """Whether a file is not text, or one git shows no change of."""
    return as_text(data) is None or re.search(f"{BINARY}$", path, re.IGNORECASE) is not None


def problems_of(files: list[tuple[str, str, bytes]], listed: dict[str, str]) -> list[str]:
    """What is wrong with `files`, each a mode, a path and what is in it."""
    problems = []
    for mode, path, data in files:
        if not NAME.fullmatch(path):
            problems.append(f"{path!a}: a name with other characters than plain letters, digits and signs")
        if mode == SUBMODULE:
            continue
        if mode not in (FILE, PROGRAM):
            problems.append(f"{path!a}: not a plain file (mode {mode})")
        elif path.lower().rpartition("/")[2] == ".gitattributes" and as_text(data) is None:
            problems.append(f"{path!a}: must be text: git reads it all the same, and listing it does not show what it says")
        elif is_to_be_listed(path, data):
            if path not in listed:
                problems.append(f"{path!a}: not text, or not shown by git, and not listed in {LISTED}")
            elif hashlib.sha256(data).hexdigest() != listed[path]:
                problems.append(f"{path!a}: not the file listed in {LISTED}")
        else:
            if path in listed:
                problems.append(f"{path!a}: listed in {LISTED}, but it is text")
            text = as_text(data) or ""
            problems += [f"{path!a}: {problem}" for problem in text_problems(text)]
            if path.lower().rpartition("/")[2] == ".gitattributes":
                problems += [f"{path!a}: {problem}" for problem in attribute_problems(path, text)]
    there = {path for mode, path, _ in files if mode != SUBMODULE}
    problems += [f"{LISTED}: {path!a} is not a file of the repository" for path in listed if path not in there]
    return problems


def git(*arguments: str, given: bytes | None = None) -> bytes:
    return subprocess.run(["git", *arguments], cwd=ROOT, input=given, stdout=subprocess.PIPE, check=True).stdout


def indexed_files() -> list[tuple[str, str, bytes]]:
    """Each file of git's index: its mode, path and content."""
    entries = []
    for entry in git("ls-files", "--stage", "-z").split(b"\0")[:-1]:
        about, path = entry.split(b"\t", 1)
        mode, blob, _ = about.decode().split(" ")
        entries.append((mode, path.decode("utf-8", "backslashreplace"), blob))
    wanted = [blob for mode, _, blob in entries if mode != SUBMODULE]
    answer = git("cat-file", "--batch", given="".join(f"{blob}\n" for blob in wanted).encode())
    contents = {}
    at = 0
    for blob in wanted:
        end = answer.index(b"\n", at)
        name, kind, size = answer[at:end].decode().split(" ")
        if name != blob or kind != "blob":
            raise ValueError(f"git gave {name} {kind} for {blob}")
        contents[blob] = answer[end + 1 : end + 1 + int(size)]
        at = end + 1 + int(size) + 1
    return [(mode, path, contents.get(blob, b"")) for mode, path, blob in entries]


def main(arguments: list[str]) -> int:
    files = indexed_files()
    if arguments == ["--write"]:
        lines = [
            f"{hashlib.sha256(data).hexdigest()}  {path}\n"
            for mode, path, data in files
            if mode != SUBMODULE and is_to_be_listed(path, data)
        ]
        (ROOT / LISTED).write_text("".join(lines), encoding="utf-8", newline="\n")
        print(f"{len(lines)} files listed in {LISTED}: stage it, and look at each one that is new")
        return 0
    if arguments:
        print(__doc__, file=sys.stderr)
        return 2
    texts = {path: data for _, path, data in files}
    listed, problems = listed_files(texts.get(LISTED, b"").decode("utf-8", "replace"))
    problems += problems_of(files, listed)
    if problems:
        print("\n".join(problems), file=sys.stderr)
        print(
            f"\n{len(problems)} problems. Write a character as an escape, such as \\u202E, or in words."
            f" For a file that is not text, see {Path(__file__).name} --write.",
            file=sys.stderr,
        )
        return 1
    texts_read = sum(mode != SUBMODULE for mode, _, _ in files) - len(listed)
    print(f"{texts_read} files with no hidden or look-alike character; {len(listed)} that are not text, each as listed")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
