# Reviewing a change by its risk

Agreed by the maintainer on 23 December 2026 ([what was decided](#decided)).
[GOVERNANCE.md](https://github.com/lasrod/assurance-forge/blob/main/GOVERNANCE.md)
says who decides; this page says how much each change needs.

Agents write most of the code here, and agents review it. That is fast, and
enough for most changes. For some, a mistake costs so much that a person has to
have looked. This page says which.

## Four classes

A change has the highest class any part of it reaches. **What counts is what
goes wrong if the change is wrong, and whose boundary it crosses**: not how many
lines it has, nor who or what wrote it.

| Class | What it is | Examples | Before it merges |
|---|---|---|---|
| **1. Routine** | A mistake is seen at once and undone by the next change | Words, styling, documentation of what is there, code moved between files, tests added | The required checks; an agent's review |
| **2. Ordinary** | A feature or a fix behind the boundaries that exist | A panel, a layout rule, a new check in Problems, a minor version of a dependency | Class 1, and a test that shows it working; an interface change checked in the running application |
| **3. High** | A mistake may change a safety argument, break a user's file or let something through, and not be noticed | Reading or writing SACM; a GSN to SACM mapping; an edit command; a file format; an MCP tool's meaning; what an agent may do; anything sent out of the machine; parsing of files from others; cryptography; CI permissions, the ruleset's checks, the release and deploy workflows; a new boundary between parts, or an exception to one | Class 2; a second agent's review that did not see the first; [Codex's review](#codexs-review); **the maintainer's own approval of the decision**, recorded |
| **4. Release and policy** | It is done in the project's name | Publishing a release, deploying `app.`, a security statement or acceptance of a risk, a licence, a policy, the repository's settings, making a vulnerability public | **The maintainer, in person.** No agent does it |

In doubt between two, take the higher. The class adds to
[how a change reaches `main`](https://github.com/lasrod/assurance-forge/blob/main/GOVERNANCE.md#how-a-change-reaches-main);
it gives no agent leave to merge.

## A change from outside

The project takes no code from outside: only a contributor the maintainer has
accepted can open a pull request, and there is none today. What follows is for the
day there is one. A pull request from anyone but the maintainer, the maintainer's agents and the
project's automation is **at least class 3, whatever it changes**, and the
maintainer reads every line and merges it in person
([governance](https://github.com/lasrod/assurance-forge/blob/main/GOVERNANCE.md#what-comes-from-outside)).
A contributor's branch is in this repository, where the checks start by themselves,
so what they can reach is closed before the first contributor is accepted. The
maintainer looks for these before merging:

- a workflow, a build script, a test or an install hook that would run something
  on GitHub's machines or on a developer's;
- a new or changed dependency, or a lock file that changes more than its
  manifest does;
- network use, a program started, a file read or written, or `unsafe`, where the
  change does not need it;
- text that is encoded, minified, generated or invisible, and binary files;
- instructions to an agent, in `AGENTS.md`, `CLAUDE.md`, `.claude/`, a comment or
  a test file;
- a check, a test or a rule made weaker, and any part that the description does
  not explain.

A part nobody can explain is not merged.

## Codex's review

The agents that write and review here are nearly all of one kind, Claude, and
may miss the same things. So a class 3 change is also reviewed by Codex, OpenAI's
agent. On its first trial, on two security checks, it found eight mistakes that
two of Claude's reviews had missed (#1725).

```bash
python .github/scripts/codex_review.py --dry-run   # what would be sent
python .github/scripts/codex_review.py             # the review, of what this branch has and main has not
python .github/scripts/codex_review.py --read security crates/af-mcp/src   # files and folders of main as they are; or --read bugs
```

- **When:** once the change is ready and pushed, before it merges. After repairs that
  change more than what it found, once more.
- **What is sent to OpenAI:** the commits' messages without their addresses, the
  change and the files it touches, with Codex's own instructions. The script reads
  them from a new copy of the public repository, made without an account, and
  stops when the commit is not there. Codex would add the folder with the user's
  name, the time zone and the names of its skills: that is turned off, and the
  script asks Codex first what it would add, and stops when it is anything of the
  computer.
  **Never the fix of a vulnerability that is not public yet**, nor anything of
  a user's.
- **Parts of the code as they are**, with `--read`: the files named are sent whole,
  from `main` on GitHub, and it stops when they are more than one review takes.
  It is asked for security or for bugs. An exploitable vulnerability it finds in a
  release is not a public issue ([SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md)).
- **Which model:** the one the script names, `MODEL`. Each review ends with the
  model that Codex says answered.
- **Who pays:** the maintainer's ChatGPT subscription, **never a key for OpenAI's
  API**. The script stops unless Codex says it is logged in with ChatGPT, and
  tells Codex to take no other login.
- **What it says is not taken as true:** the agent that has the change checks each
  finding against the code, repairs what is real, and says in the pull request
  what was found, what was not repaired and why, and what Codex was not given:
  the script names each file it leaves out.
- **When it cannot run**, because Codex is not there, the subscription's limit is reached
  or the change is too large to send, the pull request says so. The other reviews
  and the maintainer's approval are still needed.

A change that Codex wrote is reviewed by an agent of another company instead. It is
an agent's review, and counts as no more than that.

## Three kinds of review, never mixed up

| | Who | Said as |
|---|---|---|
| **Agent review** | An agent that did not write the change, or the same one in a fresh session | "Reviewed by an agent" |
| **Maintainer's approval** | The maintainer, who also answers for the change: not independent | "Approved by the maintainer", with the date and where |
| **Independent review** | A qualified person who neither wrote the change nor answers for it | "Independently reviewed by", and the name |

**There is no independent review today**, because there is one maintainer. A page
or a release statement never suggests otherwise. Nor does an agent's review
count as a person's, however many agents took part.

**What the maintainer approves** is the decision, not each line: what the change
makes possible or refuses, and how that was tested. The record quotes the
maintainer's words or links to them, in the pull request. A plan the maintainer
has agreed to, with its decision ids, is the approval of the changes that build
it as it is written; a change that departs from it needs its own.

**One limitation:** agents work under the maintainer's GitHub account, so GitHub
cannot show which of the two pressed a button. The record is what the maintainer
said, and an agent that writes it down is trusted to do so truthfully.

## When a person is needed and there is none

- **The maintainer is away:** a class 3 or 4 change waits. Agents go on
  preparing changes of classes 1 and 2, which still merge only as the maintainer
  has told them to ([governance](https://github.com/lasrod/assurance-forge/blob/main/GOVERNANCE.md#roles)).
- **An independent reviewer is needed** (an audit, a certification claim): the
  claim is not made. The gap is listed in #1182 or #897 and in the release's
  verification report, until there is a person.
- **An exploited vulnerability:** the fix goes first with the maintainer's
  approval alone, and a second agent's review and the record follow within a
  week. Codex's follows once the fix and the vulnerability are public:
  `python .github/scripts/codex_review.py <the merge on main>`.

## What a pull request says

Two lines in its description, from the template: its class with the reason, and
what is left uncertain. For class 3 also the approval, and what Codex found.

> **Class:** 3. A counter goal can defeat a goal, and how that is written in SACM.
> **Approval:** the plan, DF1 to DF10, agreed by the maintainer on 5 December 2026.
> **Codex:** found two; one repaired, the other is meant so, because the standard asks for it.
> **Left uncertain:** no other SACM tool was at hand to read the file.

> **Class:** 1. Moves code between files; the same tests pass.
> **Left uncertain:** nothing.

## A second person

The one thing that would raise this project's assurance most is a second trusted
maintainer. Agents cannot provide it. When there is one: class 3 needs the
approval of the one who did not write or direct the change, both can release,
and [Continuity](https://github.com/lasrod/assurance-forge/blob/main/GOVERNANCE.md#continuity)
is rewritten.

## Decided

By the maintainer on 23 December 2026 (#1502, #1526), as proposed:

| | Decided | Not chosen |
|---|---|---|
| The four classes, and what is in class 3 | As above | Another division |
| An agreed plan approves the changes that build it | Yes: otherwise each step of a plan waits for the maintainer | An approval on each class 3 pull request |
| Checks on the current `main` before a merge | No setting changed | Require branches to be up to date, or a merge queue |
| An account of their own for agents | Worth doing, and not yet done: the maintainer makes it. Until then the limitation above holds | Leave it as it is |

By the maintainer on 26 December 2026: Codex reviews each class 3 change, paid by
the ChatGPT subscription and never through OpenAI's API directly.
