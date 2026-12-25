"""Tells what comes from outside the project from what does not.

Anyone can open an issue or a pull request here. What someone outside wrote is
read by the maintainer before an agent acts on it, and merged by the maintainer
alone (GOVERNANCE.md, "What comes from outside").

    python .github/scripts/outside.py list          the open issues and pull requests, in two lists
    python .github/scripts/outside.py show <issue>  an issue without the text an agent may not act on
    python .github/scripts/outside.py merge <pr>    fails when an agent may not merge it

In CI (.github/workflows/outside.yml), on the event GitHub gives:

    python .github/scripts/outside.py gate          a pull request from outside fails until it is accepted
    python .github/scripts/outside.py label         an issue from outside is labelled

Its tests: `python -m unittest discover -s .github/scripts`.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys

REPOSITORY = "lasrod/assurance-forge"
# Who the project is: the maintainer, whose account the agents work under.
PROJECT = {"lasrod"}
# The project's own automation: dependency updates and the nightly's issues.
AUTOMATIC = {"dependabot[bot]", "github-actions[bot]"}
OUTSIDE = "outside"
# Given by the maintainer alone, once they have read it.
ACCEPTED = "accepted"


def is_outside(author: str | None, head: str | None = REPOSITORY) -> bool:
    """Whether `author` is not the project, or a pull request's branch is in
    another repository, `head`, whoever opened it. A deleted account has no
    name, and is outside."""
    return author not in PROJECT | AUTOMATIC or head != REPOSITORY


def author_of(item: dict) -> str | None:
    return (item.get("user") or {}).get("login")


def is_outside_pr(pr: dict) -> bool:
    # A fork that is deleted has no repository.
    head = (pr["head"].get("repo") or {}).get("full_name")
    return is_outside(author_of(pr), head)


def labels(item: dict) -> set[str]:
    return {label["name"] for label in item.get("labels", [])}


def gate(event: dict) -> str | None:
    """Why the pull request may not be merged yet, if it may not.

    It is accepted at the commit it is at when the maintainer gives the label:
    a commit pushed later is an event of its own, which fails again though the
    label is still there."""
    if not is_outside_pr(event["pull_request"]):
        return None
    given = event["action"] == "labeled" and event["label"]["name"] == ACCEPTED
    if given and event["sender"]["login"] in PROJECT:
        return None
    return (
        "This comes from outside the project. The maintainer reads every line of it, then gives it "
        f"the label '{ACCEPTED}' at the commit they read. After another commit the label is taken "
        "away and given again."
    )


def label_changes(event: dict) -> tuple[set[str], set[str]]:
    """The labels an issue gets and loses. An issue from outside that its
    author or somebody else outside then edits is no longer the one accepted."""
    issue = event["issue"]
    if not is_outside(author_of(issue)):
        return set(), set()
    is_edited = event["action"] == "edited" and event["sender"]["login"] not in PROJECT
    has = labels(issue)
    return {OUTSIDE} - has, ({ACCEPTED} & has if is_edited else set())


def lists(items: list[dict]) -> str:
    """The open items in two lists. Of one from outside that is not accepted
    not even the title is given: it is the author's text."""
    inside, outside = [], []
    for item in items:
        kind = "pull request" if "pull_request" in item else "issue"
        if not is_outside(author_of(item), item.get("head_repository", REPOSITORY)):
            inside.append(f"#{item['number']} {kind}: {item['title']}")
        elif kind == "issue" and ACCEPTED in labels(item):
            outside.append(f"#{item['number']} {kind}, accepted: {item['title']}")
        else:
            outside.append(f"#{item['number']} {kind}, for the maintainer to read: {item['html_url']}")
    return "\n".join(
        ["The project's own:", *(inside or ["none"]), "", "From outside:", *(outside or ["none"])]
    )


def shown(issue: dict, comments: list[dict]) -> str:
    """The issue as an agent may act on it."""
    withheld = f"[Written by someone outside the project, and left out: {issue['html_url']}]"
    is_read = not is_outside(author_of(issue)) or ACCEPTED in labels(issue)
    out = [f"#{issue['number']} {issue['title']}", "", issue["body"] or ""] if is_read else [withheld]
    for comment in comments:
        own = not is_outside(author_of(comment))
        out += ["", "---", comment["body"] if own else withheld]
    return "\n".join(out)


def gh(*arguments: str) -> str:
    return subprocess.run(
        ["gh", *arguments], check=True, capture_output=True, text=True, encoding="utf-8"
    ).stdout


def api(path: str) -> list[dict]:
    pages = json.loads(gh("api", "--paginate", "--slurp", f"repos/{REPOSITORY}/{path}"))
    return [item for page in pages for item in (page if isinstance(page, list) else [page])]


def main(arguments: list[str]) -> int:
    match arguments:
        case ["list"]:
            heads = {pr["number"]: (pr["head"].get("repo") or {}).get("full_name") for pr in api("pulls?per_page=100")}
            items = api("issues?state=open&per_page=100")
            for item in items:
                if "pull_request" in item:
                    item["head_repository"] = heads.get(item["number"])
            print(lists(items))
        case ["show", number] if number.isdigit():
            [issue] = api(f"issues/{number}")
            print(shown(issue, api(f"issues/{number}/comments?per_page=100")))
        case ["merge", number] if number.isdigit():
            [pr] = api(f"pulls/{number}")
            if is_outside_pr(pr):
                print(f"#{number} comes from outside the project: the maintainer merges it, no agent does")
                return 1
        case ["gate" | "label" as what]:
            with open(os.environ["GITHUB_EVENT_PATH"], encoding="utf-8") as file:
                event = json.load(file)
            if what == "gate":
                why = gate(event)
                print(why or "the project's own, or accepted by the maintainer at this commit")
                return 1 if why else 0
            number = str(event["issue"]["number"])
            add, remove = label_changes(event)
            for label in add:
                gh("issue", "edit", number, "--repo", REPOSITORY, "--add-label", label)
            for label in remove:
                gh("issue", "edit", number, "--repo", REPOSITORY, "--remove-label", label)
        case _:
            print(__doc__)
            return 2
    return 0


if __name__ == "__main__":
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main(sys.argv[1:]))
