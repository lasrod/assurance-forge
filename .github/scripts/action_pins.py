"""Each action a workflow uses is pinned to its own project's commit, and to the
version its comment names (#1701, DE4 of docs/security/threat-model.md).

GitHub finds a commit that exists only in a fork under the original
repository's name too, so 40 hexadecimal characters after `owner/action@` do
not say whose code runs. A tag is the original repository's alone: this asks
it, with git, which commit the tag in the comment names, and the pin must be
that one.

    python .github/scripts/action_pins.py

Only lines written as they are here are read. Any other line that has the word
`uses`, or a key whose word is written elsewhere, is refused, not passed over;
a comment may have the word, but not as a key. What a `run:` step fetches and
runs is not read. Needs git and the network; no token.

Its tests: `python -m unittest discover -s .github/scripts`.
"""

from __future__ import annotations

import os
import re
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKFLOWS = ROOT / ".github" / "workflows"

# Actions that publish no version for what we use: the pin must be in the
# history of the branch named here, which its comment names too.
ON_A_BRANCH = {"dtolnay/rust-toolchain": "master"}

NAME = r"[A-Za-z0-9_][A-Za-z0-9_.-]*"
PIN = re.compile(
    rf"\s*(?:- )?uses: (?P<repository>{NAME}/{NAME})(?:/{NAME})*"
    r"@(?P<commit>[0-9a-f]{40}) # (?P<version>v\d+\.\d+\.\d+|[a-z]+)"
)
# A job's, by its place: a step that names a path here runs an action, which
# another step may have put there.
OWN_WORKFLOW = re.compile(rf" {{4}}uses: \./\.github/workflows/{NAME}\.ya?ml")
# The word as a key may be spelt or placed otherwise: with escapes in double
# quotes, after a "?" with its colon on the next line, or as an alias, "*word :".
OTHER_KEY = re.compile(
    r"\\[xuU][0-9A-Fa-f]|(?:^|[\s{\[,])(?:\?(?:\s|$)|\*[^\s,\[\]{}]+\s*:(?:\s|$))"
)
WORD = re.compile(r"(?<![\w-])uses(?![\w-])")
# A line that starts with # may be inside a quoted text, and not a comment. The
# word is a key there before a colon, or at the end of a ${{ }}.
IN_A_COMMENT = re.compile(r"(?<![\w-])uses[\"']?\s*(?::|\}\})")

Pin = tuple[str, str, str]  # repository, commit, version


def pins(text: str) -> tuple[set[Pin], list[str]]:
    """The pins of a workflow, and the lines that may use an action in a way
    not read here. `splitlines` ends a line wherever YAML may, and more."""
    found: set[Pin] = set()
    refused = []
    for number, line in enumerate(text.splitlines(), 1):
        word = IN_A_COMMENT if line.lstrip().startswith("#") else WORD
        if pin := PIN.fullmatch(line):
            found.add((pin["repository"], pin["commit"], pin["version"]))
        elif not OWN_WORKFLOW.fullmatch(line) and (word.search(line) or OTHER_KEY.search(line)):
            refused.append(f"line {number}: {line.strip()}")
    return found, refused


def tags(listing: str) -> dict[str, str]:
    """The commit each tag names, from `git ls-remote --tags`. An annotated tag
    is listed twice, and the line ending in ^{} has the commit."""
    names = {}
    for line in listing.splitlines():
        commit, _, name = line.partition("\t")
        name = name.removeprefix("refs/tags/")
        if name.endswith("^{}"):
            names[name.removesuffix("^{}")] = commit
        else:
            names.setdefault(name, commit)
    return names


def problem(pin: Pin, tags_of, history_of) -> str | None:
    """What is wrong with a pin, asking `tags_of(repository)` and
    `history_of(repository, branch)`."""
    repository, commit, version = pin
    if branch := ON_A_BRANCH.get(repository):
        if version != branch:
            return f"the comment names {version}, not {branch}"
        if commit not in history_of(repository, branch):
            return f"the commit is not on {branch} of {repository}"
        return None
    if not version.startswith("v"):
        return f"the comment names {version}, not a version"
    named = tags_of(repository).get(version)
    if named is None:
        return f"{repository} has no version {version}"
    if named != commit:
        return f"{version} of {repository} is {named}"
    return None


def git(*arguments: str) -> str:
    """Runs git, three times at most: GitHub may not answer once."""
    # A repository that is not there makes git ask for a password: never wait.
    environment = {**os.environ, "GIT_TERMINAL_PROMPT": "0"}
    for attempt in range(3):
        done = subprocess.run(
            ["git", *arguments], capture_output=True, text=True, encoding="utf-8",
            env=environment, stdin=subprocess.DEVNULL, timeout=120,
        )
        if done.returncode == 0:
            return done.stdout
        time.sleep(5 * attempt)
    raise RuntimeError(f"git {' '.join(arguments)}: {done.stderr.strip()}")


def ask_tags(repository: str) -> dict[str, str]:
    return tags(git("ls-remote", "--tags", f"https://github.com/{repository}"))


def ask_history(repository: str, branch: str) -> set[str]:
    # The branch's commits alone, without their files. A fork's commit is not
    # among them, whatever GitHub answers when asked for it by name.
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as folder:
        git("init", "--quiet", "--bare", folder)
        git("-C", folder, "fetch", "--quiet", "--filter=tree:0", "--no-tags",
            f"https://github.com/{repository}", f"refs/heads/{branch}:refs/heads/asked")
        return set(git("-C", folder, "rev-list", "refs/heads/asked").split())


def main() -> int:
    found: set[Pin] = set()
    wrong = []
    for path in sorted([*WORKFLOWS.glob("*.yml"), *WORKFLOWS.glob("*.yaml")]):
        here, refused = pins(path.read_text(encoding="utf-8"))
        found |= here
        wrong += [f"{path.name}, {line}: write it as `uses: owner/action@<commit> # v1.2.3`, or in other words" for line in refused]
    listed = sorted(found)
    with ThreadPoolExecutor(8) as several:
        for pin, said in zip(listed, several.map(lambda pin: problem(pin, ask_tags, ask_history), listed)):
            if said:
                wrong.append(f"{pin[0]}@{pin[1]}: {said}")
    if not found:
        wrong.append("no action read")
    print("\n".join(wrong) or f"{len(found)} pinned actions, each its own project's commit")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
