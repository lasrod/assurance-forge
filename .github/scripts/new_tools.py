"""No action, tool, Rust compiler or Python package is taken in during its first week (#1712;
DE1 and DE4 of docs/security/threat-model.md), as ui/scripts/new-versions.mjs
asks of the libraries in the lockfiles.

    python .github/scripts/new_tools.py

What is read, and whose word is taken for its age:

- An action: when GitHub published the version's release, and when GitHub first
  made a check suite for the commit. A commit's own date is its author's to
  write, so it is not asked. GitHub forgets the suites of old commits: one that
  main pinned seven days ago, by GitHub's record of when main was moved, is old
  by that, and its release must be old all the same. That the commit is the version's
  is action_pins.py's to check; since when it is, nobody says, so a version
  moved to a commit made a week before is not noticed.
- A tool of taiki-e/install-action: the action, at its pinned commit, must have
  the tool's very version with a SHA-256. The tool is then as old as the action.
  A version the action does not know it would take from elsewhere, unchecked.
- `cargo install --locked` of one version: crates.io's index.
- A file of a GitHub release: when the release and the file were last published.
- An image: named by its content (its digest) and listed in IMAGES.
- requirements-docs.txt: when PyPI got each file whose hash is there.
- A Rust compiler, of a rust-toolchain.toml, a manifest's `rust-version` or a
  workflow: the day in Rust's own list of that version's files, counted from its
  end. Only one exact version is read: `stable` is whatever is newest that day.
  A `rust-version` may leave out the last number, and is then the newest of its
  line: a job checks with it, and nothing we publish is built with it.

A step that fetches with a command of FETCHES in another way is refused until it
is read here, or named in NOT_READ with its workflow and why. This finds what is overlooked, not
what is hidden, nor what a program that a step runs fetches: Playwright its
browsers, ui/scripts/wasm-tools.mjs wasm-bindgen and wasm-opt by their
checksums. A version that repairs a
vulnerability may be newer when .github/new-versions.json names it with its
advisory: `action:owner/name@<commit>`, `tool:name@1.2.3`, `pypi:name@1.2.3` or
`rust:1.2.3`. A tool of an install-action taken so is named too: its age is no longer the action's.

It guards what comes into main. A pull request's own jobs may run a new version
before this has refused it.

Needs the network, and GH_TOKEN for GitHub's answers. Only names go out.
"""

from __future__ import annotations

import base64
import http.client
import json
import os
import re
import subprocess
import sys
import time
import tomllib
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timedelta, timezone
from functools import cache
from itertools import count
from pathlib import Path

# After Python's own folders: a file beside this one cannot stand in for a
# module of Python's, which `python -I` is for.
sys.path.append(str(Path(__file__).resolve().parent))

from action_pins import ON_A_BRANCH, ROOT, WORKFLOWS, Pin, pins  # noqa: E402

DAYS = 7
EXCEPTIONS = ".github/new-versions.json"
REQUIREMENTS = "requirements-docs.txt"
INSTALLER = "taiki-e/install-action"

# Steps that fetch and whose age is not read, each with the one workflow it may
# be in, and why.
KIT = ("website-kit.yml", "the website kit's test sites (#865)")
NOT_READ = {
    "pip install -r ui/kit-sites/mkdocs/requirements.txt": KIT,
    "pip install -r ui/kit-sites/sphinx/requirements.txt": KIT,
    "npm install --no-audit --no-fund": KIT,
    "npx docusaurus build --out-dir build": KIT,
    "npx antora --stacktrace antora-playbook.yml": KIT,
    "npm install --prefix ui/kit-sites --no-audit --no-fund --no-save": KIT,
    "npx --prefix ui/kit-sites playwright install --with-deps --only-shell chromium": KIT,
    'curl -fsSL -o ui-bundle.zip "$ANTORA_UI_URL"': KIT,
    'gh release download "$TAG" --pattern "$file" --dir "$RUNNER_TEMP/out"': ("web.yml", "this project's own release"),
    """gh release download "$tag" --repo "$GITHUB_REPOSITORY" --pattern '*.cdx.json' --dir "$RUNNER_TEMP/released\"""": ("released.yml", "this project's own release: its SBOMs, read and not run"),
    'echo "RUSTUP_TOOLCHAIN=$version" >> "$GITHUB_ENV"': ("ci.yml", "the manifests' `rust-version`, read there"),
    'cargo --version | grep -F "cargo ${{ steps.declared.outputs.version }}."': ("ci.yml", "compares a version, and fetches nothing"),
}

# What a step asks of rustup: the compiler of a rust-toolchain.toml, or a part
# of it.
RUSTUP = {"rustup toolchain install", "rustup show active-toolchain", "rustup component add llvm-tools-preview"}

# The images a step runs, by their very content, each with why it was taken:
# a registry does not say when it was given one.
IMAGES = {
    "ghcr.io/zaproxy/zaproxy:2.17.1@sha256:d0fa70b1d435b883ed66ab97f8b50a5406dc75e9fbaeef80a8884293c8f9437c": "released 29 November 2026",
}

OPTIONS = r"(?:-\S+ (?:[^\s-]\S* )?)*"
FETCHES = re.compile(
    # By its name alone or with its folder.
    r"(?<![\w.-])(?<!cache: )(?:(?:curl|wget|pip[\d.]*|pipx|uvx?|gem|npx|bunx|brew|choco|winget)(?:\.exe|\.cmd)?|(?:iwr|irm|Invoke-WebRequest|Invoke-RestMethod"
    rf"|(?:docker|podman)(?:\.exe)? {OPTIONS}(?:(?:container|image|buildx) )?(?:run|pull|build|create|compose|bake)"
    rf"|cargo(?:\.exe)? (?:\+\S+ )?{OPTIONS}(?:install|binstall|update)|go (?:install|get)|dotnet tool install|git(?:\.exe)? {OPTIONS}clone"
    rf"|npm(?:\.cmd)? {OPTIONS}(?:install|i|ci|add|exec|x|update)|pnpm(?:\.cmd)? (?:{OPTIONS}(?:dlx|add|update|up)|.*--(?:no-frozen-lockfile|frozen-lockfile[= ]false))"
    rf"|yarn(?:\.cmd)? {OPTIONS}(?:install|add|dlx|up)|bun {OPTIONS}(?:add|install|x)"
    r"|gh (?:release download|extension install|run download)))(?=[\s\"']|$)"
    # By any path, and with the name or the version in quotes.
    r"|(?<![\w-])rustup(?:-init)?(?:\.exe|\.sh)?[\"']?(?=\s|$)"
    r"|(?<![\w-])(?:cargo(?:-\w+)?|rust[\w-]+|clippy-driver)(?:\.exe)?[\"']?\s+[\"']?[+$]\S"
    r"|RUSTUP_\w+"
    # A job's or a service's image.
    r"|^\s*(?:container|image):(?:\s|$)",
    re.IGNORECASE,
)
VERSION = r"\d+\.\d+\.\d+"
CARGO = re.compile(rf"cargo install (?P<name>[a-z0-9-]+) --locked --version (?P<version>{VERSION})")
DOWNLOAD = re.compile(
    r"curl -fsSL -o [\w.-]+ \"?https://github\.com/(?P<repository>[\w.-]+/[\w.-]+)/releases/download/(?P<tag>[\w.-]+)/(?P<file>[\w.-]+)\"?"
)
LOCAL = re.compile(r"curl (?:--[a-z-]+ (?:[\w/]+ )?)+http://127\.0\.0\.1:\d+/")
IMAGE = re.compile(r"(?:timeout \d+ )?docker run (?:--rm |--network host |--add-host [\w.:-]+ |-v \"[^\" ]+\" )+(?P<image>[\w./-]+:[\w.-]+@sha256:[0-9a-f]{64}) [^;&|`$()<>]+(?:\|\| code=\$\?)?")
APT = re.compile(r"sudo apt-get install -y --no-install-recommends [\w.\s-]+")
TOOLS = re.compile(rf"(?P<indent> +)tool: (?P<tools>[a-z0-9-]+@{VERSION}(?:,[a-z0-9-]+@{VERSION})*)")
REQUIREMENT = re.compile(r"(?P<name>[a-z0-9._-]+)==(?P<version>[0-9][0-9a-z.]*)(?: ; [\w.\s'\"=<>!()~,]+)? \\")
# A command that YAML puts together from several lines: none is read whole.
FOLDED = re.compile(r"^(?P<indent> *)(?:- )?run:(?: *>.*| +[^|>\s].*\n(?P=indent) (?! *(?:- )?[\w-]+:(?:\s|$)) *\S.*| *\n(?P=indent) .*)", re.MULTILINE)
HASH = re.compile(r"    --hash=sha256:(?P<hash>[0-9a-f]{64})(?P<more> \\)?")
RUST_ACTION = "dtolnay/rust-toolchain"
RUST = re.compile(r"[0-9]+\.[0-9]+\.[0-9]+|nightly-[0-9]{4}-[0-9]{2}-[0-9]{2}")
RUST_VERSION = re.compile(r"[0-9]+\.[0-9]+(?:\.[0-9]+)?")
# The step that checks with the manifests' `rust-version`: all its lines, and
# right after it the action that takes what it says.
DECLARED = "${{ steps.declared.outputs.version }}"
DECLARED_BY = [
    "- id: declared",
    "shell: bash",
    "run: |",
    """version=$(sed -nE 's/^rust-version = "([0-9.]+)"$/\\1/p' "${{ matrix.manifest }}")""",
    """if [ -z "$version" ]; then echo "no rust-version in ${{ matrix.manifest }}"; exit 1; fi""",
    """echo "version=$version" >> "$GITHUB_OUTPUT\"""",
    """echo "RUSTUP_TOOLCHAIN=$version" >> "$GITHUB_ENV\"""",
]
# What a workflow may do with a rust-toolchain.toml: be started by a change to
# it, and see that a build did not change it.
TOOLCHAIN_FILE = re.compile(r"- rust-toolchain\.toml|run: git diff --exit-code -- [\w./ -]+")
# The other actions with Rust in their name that may be used: they install none.
NO_COMPILER = {"Swatinem/rust-cache"}
ADVISORY = re.compile(r"GHSA(?:-[0-9a-z]{4}){3}|RUSTSEC-\d{4}-\d{4}|PYSEC-\d{4}-\d+|CVE-\d{4}-\d{4,}")


def installed(text: str) -> tuple[set[tuple[str, str, str]], list[str]]:
    """The tools a workflow has install-action install, `(commit, name,
    version)`, and the uses of it that are written otherwise: `with:` and
    `tool:` alone follow it, so nothing turns its checks off."""
    lines = text.splitlines()
    found, refused = set(), []
    for at, line in enumerate(lines):
        used = re.search(rf"{INSTALLER}@([0-9a-f]{{40}})", line, re.IGNORECASE)
        if not used or line.lstrip().startswith("#"):
            continue
        after_it = [one for one in lines[at + 1 :] if not re.fullmatch(r"\s*(?:#.*)?", one)]
        rest = [*after_it[:3], "", "", ""]
        tool = TOOLS.fullmatch(rest[1])
        after = len(rest[2]) - len(rest[2].lstrip())
        if rest[0].strip() != "with:" or not tool or (rest[2].strip() and after >= len(tool["indent"])):
            refused.append(f"line {at + 1}: {INSTALLER} takes `tool: name@1.2.3` and nothing else")
            continue
        found |= {(used[1], *one.split("@")) for one in tool["tools"].split(",")}
    return found, refused


def fetched(text: str, workflow: str = "") -> tuple[set[tuple[str, ...]], list[str]]:
    """What the steps of a workflow, by its file's name, fetch: `("cargo", name,
    version)` and `("release", repository, tag, file)`, and the lines not read."""
    whole = "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))
    # Whatever is given to a name anywhere in the file, by YAML or by a shell.
    values: dict[str, set[str]] = {}
    # Looked ahead for, so that a line is read for each name in it.
    for name, value in re.findall(r"(?<![\w-])(?=([A-Za-z_]\w*)[\"']?(?::(?=\s)|\s*\+?=)[ \t]*(.*))", whole):
        values.setdefault(name, set()).add(value.strip())

    def value(name: re.Match) -> str:
        # Two values, or one that is not plain: which holds here is not known.
        known = values.get(name[1], set())
        only = next(iter(known)) if len(known) == 1 else ""
        return only if re.fullmatch(r"[\w.-]+", only) else name[0]

    found, refused = set(), [" ".join(one[0].split()) for one in FOLDED.finditer(whole)]
    for line in re.sub(r"\s*\\\n\s*", " ", whole).splitlines():
        line = re.sub(r"(?<=\S)[ \t]+", " ", line)
        if not FETCHES.search(line):
            continue
        line = re.sub(r"^(?:- )?run: ", "", line.strip())
        step = re.sub(r"\$\{(\w+)\}", value, line)
        if re.sub(r"\s+#.*", "", step) in RUSTUP:
            continue
        if one := CARGO.fullmatch(step):
            found.add(("cargo", one["name"], one["version"]))
        elif one := DOWNLOAD.fullmatch(step):
            found.add(("release", one["repository"], one["tag"], one["file"]))
        elif (one := IMAGE.fullmatch(step)) and one["image"] in IMAGES:
            continue
        elif step != f"pip install --require-hashes -r {REQUIREMENTS}" and NOT_READ.get(line, ("",))[0] != (workflow or None) and not LOCAL.fullmatch(step) and not APT.fullmatch(step):
            refused.append(line)
    return found, refused


def compilers(text: str) -> tuple[set[str], list[str]]:
    """The Rust versions a workflow has rust-toolchain install, and the uses of
    it that name no one version."""
    lines = [line for line in text.splitlines() if not re.fullmatch(r"\s*(?:#.*)?", line)]
    found, refused, read = set(), [], set()
    plain = [re.sub(r"\s+#.*", "", line).strip() for line in lines]
    # Where what the whole step says is taken, and the lines of those steps.
    after_it = {at for at in range(len(lines)) if plain[max(at - len(DECLARED_BY), 0) : at] == DECLARED_BY}
    its_own = {at - back for at in after_it for back in range(1, len(DECLARED_BY) + 1)}
    for at, line in enumerate(lines):
        used = re.search(r"uses:\s*[\"']?([\w.-]+/[\w./-]+)", line)
        if "RUSTUP_TOOLCHAIN" in line and at not in its_own:
            refused.append(f"RUSTUP_TOOLCHAIN is set to something else than a manifest's rust-version: {plain[at]}")
        if not used and "rust-toolchain" in plain[at].lower() and not TOOLCHAIN_FILE.fullmatch(plain[at]):
            refused.append(f"a step that may write the file rustup reads: {plain[at]}")
        if after_it and re.search(r"(?<![\w.-])manifest[\"']?\s*:", plain[at]) and not re.fullmatch(r"(?:- )?manifest: (?:[\w-]+/)*Cargo\.toml", plain[at]):
            refused.append(f"not a manifest that is read: {plain[at]}")
        if used and used[1] == RUST_ACTION:
            following = [*lines[at + 1 :], "", ""]
            name = following[1].strip().removeprefix("toolchain: ")
            read.add(at + 2)
            if following[0].strip() != "with:" or name == following[1].strip() or not (RUST.fullmatch(name) or (name == DECLARED and at in after_it)):
                refused.append(f"{RUST_ACTION} takes `toolchain:` first, with one version: {name}")
            elif name != DECLARED:
                found.add(name)
        elif used and "rust" in used[1].lower() and used[1] not in NO_COMPILER:
            refused.append(f"an action that may install a Rust compiler: {used[1]}")
        elif at not in read and re.search(r"(?:^|[\s{,])[\"']?(?:toolchain[\"']?\s*:(?:\s|$)|channel[\"']?\s*:\s*[\"']?(?:stable|beta|nightly|\d))", line):
            refused.append(f"a compiler named to something else than {RUST_ACTION}: {line.strip()}")
    return found, refused


def pinned_compiler(text: str) -> str:
    """The version a rust-toolchain.toml names."""
    of = tomllib.loads(text)
    chosen = of.get("toolchain")
    if of.keys() != {"toolchain"} or not isinstance(chosen, dict) or not chosen.keys() <= {"channel", "components", "targets"}:
        raise ValueError("a rust-toolchain.toml has a channel, components and targets, and nothing else")
    channel = chosen.get("channel")
    if not isinstance(channel, str) or not RUST.fullmatch(channel):
        raise ValueError(f"a rust-toolchain.toml names one version of Rust, not {channel}")
    return channel


def declared_compiler(text: str) -> set[str]:
    """The `rust-version` a Cargo.toml states, which CI builds with too."""
    of = tomllib.loads(text)
    stated = [part.get("rust-version") for part in (of.get("package", {}), of.get("workspace", {}).get("package", {}))]
    # `rust-version.workspace = true` is the workspace's.
    stated = [one for one in stated if one is not None and one != {"workspace": True}]
    if strange := [one for one in stated if not isinstance(one, str) or not RUST_VERSION.fullmatch(one)]:
        raise ValueError(f"not a version of Rust: {strange[0]}")
    # CI reads the line, not the key: the two must say the same, and one thing.
    if len(stated) > 1 or re.findall(r'^rust-version = "([0-9.]+)"$', text, re.MULTILINE) != stated:
        raise ValueError('CI would read another rust-version: write it once, as `rust-version = "1.88"`')
    return set(stated)


def repository_compilers(files: list[str], read) -> tuple[set[str], list[str]]:
    """The Rust versions the repository's files name, and what is refused."""
    found, refused = set(), []
    for path in files:
        name = path.rsplit("/", 1)[-1].lower()
        try:
            if name == "rust-toolchain":  # rustup takes it before the .toml
                raise ValueError("written as rust-toolchain.toml only")
            if name == "rust-toolchain.toml":
                found.add(pinned_compiler(read(path)))
            elif name == "cargo.toml":
                found |= declared_compiler(read(path))
        except ValueError as error:
            refused.append(f"{path}: {error}")
    if "rust-toolchain.toml" not in files:
        refused.append("no rust-toolchain.toml")
    return found, refused


def requirements(text: str) -> dict[tuple[str, str], set[str]]:
    """Each package of requirements-docs.txt with the hashes of its files."""
    found: dict[tuple[str, str], set[str]] = {}
    current, open_ = None, False
    for line in text.splitlines():
        if not open_ and re.fullmatch(r"\s*(?:#.*)?", line):
            continue
        if not open_ and (one := REQUIREMENT.fullmatch(line)) and (one["name"], one["version"]) not in found:
            current, open_ = found.setdefault((one["name"], one["version"]), set()), True
        elif open_ and (one := HASH.fullmatch(line)):
            current.add(one["hash"])
            open_ = bool(one["more"])
        else:
            raise ValueError(f"{REQUIREMENTS}: a line not written as uv writes it: {line}")
    if not found or open_:
        raise ValueError(f"{REQUIREMENTS} has no packages, or ends within one")
    return found


class Young(str):
    """Why something is refused that is known to be new, and nothing else: the
    one reason that an exception answers."""


def too_new(times: list, now: datetime) -> str | None:
    """Why what was published at `times` may not be taken yet, or None."""
    if not times or not all(isinstance(one, str) and re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z", one) for one in times):
        return "nobody says when it was published"
    newest = max(times, key=datetime.fromisoformat)
    age = now - datetime.fromisoformat(newest)
    if age < timedelta(0):
        return f"published at a time still to come, {newest}"
    if age < timedelta(days=DAYS):
        return Young(f"published {newest}, {age / timedelta(days=1):.1f} days ago: wait until it is {DAYS} days old")
    return None


def exceptions(text: str) -> set[str]:
    """What may be new, of what this script reads. new-versions.mjs reads the
    same file, refuses a line of another form, and minds the libraries."""
    listed = set()
    for one in json.loads(text):
        if re.match(r"action:|tool:|pypi:|rust:", one["version"]):
            if not ADVISORY.fullmatch(one["repairs"]) or (one["version"].startswith("rust:") and one["repairs"].startswith("PYSEC")):
                raise ValueError(f"{EXCEPTIONS}: not an advisory: {one['repairs']}")
            if one["version"].startswith("rust:") and not RUST.fullmatch(one["version"].removeprefix("rust:")):
                raise ValueError(f"{EXCEPTIONS}: not one version of Rust: {one['version']}")
            listed.add(one["version"])
    return listed


# How long is waited before a server that did not answer is asked again, in
# seconds: GitHub's file server has been away for longer than ten (#1785).
WAITS = (3, 7, 15, 30, 60)
# Nobody is waited for later than this after the first that did not answer, so
# that a server that stays away fails the check and not the time limit of the
# job (10 minutes, security.yml). A request itself is given half a minute.
PATIENCE = 300
_first_wait: list[float] = []


def wait_again(attempt: int) -> bool:
    """Waits before the next time a server is asked; False when it was asked enough."""
    if attempt >= len(WAITS):
        return False
    _first_wait.append(time.monotonic())
    if time.monotonic() + WAITS[attempt] > _first_wait[0] + PATIENCE:
        return False
    time.sleep(WAITS[attempt])
    return True


def ask(url: str, missing_is_none: bool = False):
    """What a server answers, asked again for some two minutes while it is
    away: JSON, or a list of it for the index's lines, or a text for Rust's
    list of a version's files. One that stays away is an error: what is not
    known is not let through."""
    headers = {"User-Agent": "new-tools-check"}
    # GitHub's token goes to GitHub alone.
    if url.startswith("https://api.github.com/") and os.environ.get("GH_TOKEN"):
        headers["Authorization"] = f"Bearer {os.environ['GH_TOKEN']}"
    for attempt in count():
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=30) as answer:
                text = answer.read().decode("utf-8")
            if url.startswith(RUST_FILES):
                return text
            return [json.loads(line) for line in text.splitlines()] if "index.crates.io" in url else json.loads(text)
        except urllib.error.HTTPError as error:
            if error.code == 404 and missing_is_none:
                return None
            if error.code in (401, 404) or not wait_again(attempt):
                raise RuntimeError(f"{url} answered {error.code}") from error
        # No connection, or one that broke, while the answer was read too.
        except (OSError, http.client.HTTPException) as error:
            if not wait_again(attempt):
                raise RuntimeError(f"{url}: {error}") from error


API = "https://api.github.com/repos"
RUST_FILES = "https://static.rust-lang.org/dist"
OURS = "lasrod/assurance-forge"


@cache
def pinned_before(ask=ask) -> frozenset[tuple[str, str]]:
    """The actions and commits that main's workflows used seven days ago. By
    GitHub's record of when main was moved: a commit's date may be older than
    the day it reached main."""
    first = ask(f"{API}/{OURS}/activity?ref=refs/heads/main&time_period=week&direction=asc&per_page=1")
    if not isinstance(first, list):
        raise ValueError("GitHub does not say when main was moved")
    before = first[0]["before"] if first else "main"  # not moved since
    files = ask(f"{API}/{OURS}/contents/.github/workflows?ref={before}")
    texts = [ask(one["git_url"])["content"] for one in files if one["name"].endswith((".yml", ".yaml"))]
    return frozenset(pin[:2] for text in texts for pin in pins(base64.b64decode(text).decode("utf-8"))[0])


def action_problem(pin: Pin, now: datetime, ask=ask) -> str | None:
    repository, commit, version = pin
    release = None
    if repository not in ON_A_BRANCH:
        release = too_new([ask(f"{API}/{repository}/releases/tags/{version}")["published_at"]], now)
    suites = ask(f"{API}/{repository}/commits/{commit}/check-suites?per_page=100")["check_suites"]
    # The oldest of a hundred: were an older one left out, the commit is
    # refused, and never taken for older than it is.
    said = too_new([min((one["created_at"] for one in suites), default=None)], now)
    # Asked only then: it takes a question for each workflow.
    if said and (repository, commit) in pinned_before(ask):
        said = None
    # What is not known first: an exception does not answer it.
    return next((one for one in (release, said) if one and not isinstance(one, Young)), release or said)


def action_label(pin: Pin) -> str:
    """As an exception names it: by its commit, for a version may be moved."""
    return f"action:{pin[0]}@{pin[1]}"


def cargo_times(name: str, version: str, ask=ask) -> list:
    # crates.io's index keeps a name of four letters or more so.
    if len(name) < 4:
        raise ValueError(f"{name}: a name this short is not read")
    times = [one.get("pubtime") for one in ask(f"https://index.crates.io/{name[:2]}/{name[2:4]}/{name}") if (one["name"], one["vers"]) == (name, version)]
    return times if len(times) == 1 else []


def release_times(repository: str, tag: str, file: str, ask=ask) -> list:
    release = ask(f"{API}/{repository}/releases/tags/{tag}")
    files = [one["updated_at"] for one in release["assets"] if one["name"] == file]
    if len(files) != 1:
        raise ValueError(f"release {tag} of {repository} has no file {file}")
    return [release["published_at"], *files]


def python_times(name: str, version: str, hashes: set[str], ask=ask) -> list:
    files = {one["digests"]["sha256"]: one["upload_time_iso_8601"] for one in ask(f"https://pypi.org/pypi/{name}/{version}/json")["urls"]}
    if strange := hashes - files.keys():
        raise ValueError(f"PyPI has no file with the hash {min(strange)}")
    return [files[one] for one in hashes]


def rust_problem(version: str, now: datetime, ask=ask) -> str | None:
    """Why a compiler may not be taken yet, or None. A version without its last
    number is the newest of its line, as rustup takes it."""
    nightly = version.removeprefix("nightly-") if version.startswith("nightly-") else None
    of = tomllib.loads(ask(f"{RUST_FILES}/{nightly}/channel-rust-nightly.toml" if nightly else f"{RUST_FILES}/channel-rust-{version}.toml"))
    said, published = of["pkg"]["rustc"]["version"], of["date"]
    number = r"\d+\.\d+\.\d+-nightly" if nightly else re.escape(version) + (r"\.\d+" if version.count(".") == 1 else "")
    if not re.match(rf"{number} \(", said) or nightly not in (None, published):
        raise ValueError(f"Rust's list for {version} is of {said}, {published}")
    # A day, not a time: the week is counted from its end, so never too short.
    day = datetime.strptime(published, "%Y-%m-%d").replace(tzinfo=timezone.utc)
    if day > now:
        return f"published on a day still to come, {published}"
    until = day + timedelta(days=DAYS + 1)
    return Young(f"published {published}: wait until {until:%Y-%m-%d}, when it is {DAYS} days old") if now < until else None


def not_known(commit: str, name: str, version: str, ask=ask) -> str | None:
    """Why install-action, at a commit, would not check a tool, or None."""
    manifest = ask(f"https://raw.githubusercontent.com/{INSTALLER}/{commit}/manifests/{name}.json", missing_is_none=True)
    files = (manifest or {}).get(version) or {}
    # The runners used here: x86-64, but for the Macs, which are ARM and run the
    # other's too. For one it lacks, install-action takes the tool from elsewhere.
    systems = all(any(re.fullmatch(system, one) for one in files) for system in ("x86_64_linux_(gnu|musl)", "(x86_64|aarch64)_macos", "x86_64_windows"))
    if not systems or not all(isinstance(one, dict) and re.fullmatch(r"[0-9a-f]{64}", one.get("hash") or "") for one in files.values()):
        return f"{INSTALLER} at its pinned commit has no checksum for it"
    return None


def files_named(name: str) -> list[str]:
    listed = subprocess.run(["git", "ls-files", "-z", "--", f":(icase,glob)**/{name}"], cwd=ROOT, capture_output=True, text=True, encoding="utf-8", check=True)
    return listed.stdout.split("\0")[:-1]


def judged(said: dict[tuple, str | None], allowed: set[str]) -> tuple[list[str], set[str]]:
    """What is wrong, and the exceptions needed. `said` has, for each label and
    what tells its uses apart, why it may not be taken, or None."""
    needed = {one[0] for one, why in said.items() if isinstance(why, Young) and one[0] in allowed}
    wrong = [f"{one[0]}: {why}" for one, why in said.items() if why and not (isinstance(why, Young) and one[0] in allowed)]
    # A tool is as old as the install-action that has its checksum: not when that is new.
    for label, *rest in said:
        if label.startswith("tool:") and rest and f"action:{INSTALLER}@{rest[0]}" in needed:
            if label in allowed:
                needed.add(label)
            else:
                wrong.append(f"{label}: {INSTALLER} is new, and says nothing of its age: name it too")
    return wrong, needed


def main() -> int:
    now = datetime.now(timezone.utc)
    wrong, work, compiler = [], {}, set()
    actions = 0
    for path in sorted([*WORKFLOWS.glob("*.yml"), *WORKFLOWS.glob("*.yaml")]):
        text = path.read_text(encoding="utf-8")
        for pin in pins(text)[0]:  # what it refuses, action_pins.py says
            actions += 1
            work[action_label(pin), pin[1]] = lambda pin=pin: action_problem(pin, now)
        tools, refused = installed(text)
        wrong += [f"{path.name}, {line}" for line in refused]
        for commit, name, version in tools:
            work[f"tool:{name}@{version}", commit] = lambda one=(commit, name, version): not_known(*one)
        rust, refused = compilers(text)
        compiler |= rust
        wrong += [f"{path.name}: {line}" for line in refused]
        steps, refused = fetched(text, path.name)
        wrong += [f"{path.name}: fetches in a way {Path(__file__).name} does not read: {line}" for line in refused]
        for kind, *one in steps:
            times = cargo_times if kind == "cargo" else release_times
            work[f"tool:{one[0]}@{one[1]}", *one] = lambda times=times, one=tuple(one): too_new(times(*one), now)
    # pip reads it from the folder the step is in: there is one, in the root.
    if len(list(files_named(REQUIREMENTS))) != 1:
        wrong.append(f"{REQUIREMENTS}: more than one file has this name")
    if not actions:
        wrong.append("no action read")
    listed = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, check=True).stdout.decode("utf-8")
    rust, refused = repository_compilers(listed.split("\0"), lambda path: (ROOT / path).read_text(encoding="utf-8"))
    wrong += refused
    for version in compiler | rust:
        work[f"rust:{version}", ""] = lambda version=version: rust_problem(version, now)
    for (name, version), hashes in requirements((ROOT / REQUIREMENTS).read_text(encoding="utf-8")).items():
        work[f"pypi:{name}@{version}", ""] = lambda one=(name, version, hashes): too_new(python_times(*one), now)

    allowed = exceptions((ROOT / EXCEPTIONS).read_text(encoding="utf-8"))

    def judge(entry):
        try:
            return entry[1]()
        except Exception as error:  # an answer of another form is no proof of age
            return f"not known: {type(error).__name__}: {error}"

    with ThreadPoolExecutor(8) as several:
        more, needed = judged(dict(zip(work, several.map(judge, work.items()))), allowed)
    wrong += more
    for label in sorted(allowed - needed):
        print(f"{label}: may leave {EXCEPTIONS}, it is old enough or not used")
    repaired = f", but {len(needed)} that repair a vulnerability" if needed else ""
    print("\n".join(sorted(wrong)) or f"{len(work)} actions, tools, Rust compilers and Python packages, each published {DAYS} days ago or more{repaired}")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
