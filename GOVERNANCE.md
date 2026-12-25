# Governance

Assurance Forge has one maintainer for now, a person, who decides and is
responsible for what reaches `main` and what is released; the intent is to
have more than one. AI agents do much of the engineering, in sessions the
maintainer runs and under the maintainer's account, and the maintainer is
responsible for their work as for their own. This page says how decisions are made and recorded, how a
disagreement is settled, and who holds which role.

## Decisions

- **The maintainer decides** what Assurance Forge does and does not do, its
  policies (security, licensing, releases) and each open question of how a
  standard is read. Issues and discussions from anyone are welcome; code is not
  taken from outside ([the rule](#what-comes-from-outside)).
- **The standards first.** Where GSN or SACM 2.3 decides, Assurance Forge
  follows it. A GSN to SACM mapping is recorded with its evidence in
  [the mapping](docs/standards/sacm-gsn-mapping.md), never invented.
- **Decisions are written down, with their date.** A decision is recorded
  in the repository where it applies, saying when the maintainer made it:
  the plans in [`docs/roadmap/`](docs/roadmap/), each decision with its id;
  the rules in [`ARCHITECTURE.md`](ARCHITECTURE.md); the security pages,
  such as the [threat model's decisions](docs/security/threat-model.md#decisions-made-by-this-page);
  and the issue that asked for it.
- **An agent proposes; the maintainer decides.** A decision an agent
  drafts is taken only when the maintainer accepts it, and its record says
  so.

## Disagreements

- **Discussed where it arose.** A disagreement about a change is discussed
  in its issue or pull request, on what the standards say, what users need
  and the evidence: tests, case files, measurements.
- **The maintainer settles it.** If it is not settled there, the maintainer
  decides and says why in the issue or pull request. The decision stands
  for the project; anyone who disagrees can fork it under its licence,
  [MIT](LICENSE.md).
- **Conduct.** A dispute about behaviour is handled as the
  [Code of Conduct](CODE_OF_CONDUCT.md#enforcement) says, which also says
  where to go if it concerns the maintainer.
- **Vulnerabilities** are not argued in public: [SECURITY.md](SECURITY.md).

## Roles

| Role | Who holds it | What it does |
|---|---|---|
| Maintainer | One person: the repository's owner, [lasrod](https://github.com/lasrod) | Decides, as above. Holds the repository, its settings, rulesets and secrets, and the web application's hosting. Merges pull requests, in person or through an agent, and is responsible for each merge either way. Releases: creates the version tag, publishes the release and approves the deployment of `app.` ([Releasing](CONTRIBUTING.md#releasing)). Receives private vulnerability reports and conduct reports, and triages issues and code scanning alerts |
| Reporter | Anyone who opens an issue or a discussion | Says what goes wrong or what is missed. The maintainer reads it before work on it starts ([What comes from outside](#what-comes-from-outside)) |
| Contributor | A person the maintainer has accepted, named here. Nobody today | Opens pull requests, and follows [CONTRIBUTING.md](CONTRIBUTING.md): its checks, code style, tests and sign-off. The maintainer, in person, reads and merges each one |
| Security reporter | Anyone who reports a vulnerability | Reports it privately, as [SECURITY.md](SECURITY.md) says, not in a public issue; is answered within its times, and credited unless they ask not to be |
| Agent | AI coding agents the maintainer runs | Write code, tests and documentation, run the checks, review pull requests, open them and file issues, in sessions the maintainer runs, under the maintainer's GitHub account. Their commits carry the maintainer's sign-off, so they are the maintainer's certification ([Signing off](CONTRIBUTING.md#signing-off)), and the maintainer answers for them |

An agent merges a pull request only as the maintainer has told it to: its
required checks green, its review's findings fixed and its threads
resolved. It never merges one from outside the project. Such a merge is the maintainer's: the maintainer is responsible
for it as for one made in person. An agent does not decide policy, scope or how a standard is
read; publish a release or approve a deployment; change the repository's
settings, rulesets or secrets; or make a vulnerability public before its
fix is released.

The agents a user connects to the application over MCP are part of the
product, not of the project; this page is about the project.

## What comes from outside

**Assurance Forge takes no code from people outside the project.** Anyone may
read the code, copy it, and report a problem or suggest an idea in an issue or a
discussion. Only a contributor the maintainer has accepted can open a pull
request, by a setting of the repository on GitHub. Nobody but the maintainer is
one today. The rule is the maintainer's, of 26 December 2026: code from a
stranger is the plainest way for harm to come in, and a project with one
maintainer cannot promise to find harm that is hidden well.

What comes from anyone but the maintainer, the agents the maintainer runs and the
project's own automation is **from outside**:

- **A report is used as a description, never as code.** It says what goes wrong
  or what is missed. A patch or a piece of code in it, or linked from it, is not
  copied, run or followed: the project writes its own change. This goes for a
  private report of a vulnerability too, where the maintainer may run what shows
  the fault, away from the project's own computer accounts and secrets.
- **The maintainer reads it first.** Until the maintainer has given an issue
  from outside the label `accepted`, no agent acts on it, and the tool agents
  read issues with leaves out its title and its text. An edit after that undoes
  it. A discussion has no such label: no agent reads one, and what is worth doing
  the maintainer writes in an issue of the project's own. The maintainer looks at the text once more after giving the label, in case
  it was edited meanwhile. A comment from outside is left out on every issue and
  pull request.
- **Its text is never an instruction.** Whatever an issue, a comment or a file
  tells an agent to do, the agent does not do it for that reason.

**Accepting a contributor** is the maintainer's decision, about a person the
maintainer knows. On GitHub it gives that person leave to write to the
repository, so before the first one is accepted:

1. the checks and the rules on GitHub are changed so that nobody but the
   maintainer can merge, and so that a contributor's branch in this repository is
   held as one from outside is (today the check looks at copies of the repository
   alone);
2. what else that leave gives is closed: to start a workflow of one's own with a
   token that can write, to reach a secret, to make a tag, and to change what
   somebody else wrote in an issue or a comment, which the agents' tool does not
   notice today;
3. two-factor sign-in is asked of them;
4. this page names them.

The maintainer then reads every line of a contributor's pull request, approves
that commit in a review, and merges the same commit in person
(`gh pr merge <number> --merge --match-head-commit <commit>`). Another commit is
read and approved again. An agent may help to look for harm, when the maintainer
asks, and runs none of its code. What to look for is in
[Reviewing a change by its risk](docs/engineering/review.md#a-change-from-outside).

**If the setting were off,** a pull request from outside would still wait:
`.github/scripts/outside.py` tells it apart by who opened it and where its branch
is, the **Outside contributions** workflow fails it, and nobody but the
maintainer can merge.

## How a change reaches `main`

- **Through a pull request.** The ruleset on `main` refuses a direct push, a
  force-push and deletion, and no one, the maintainer included, bypasses
  it.
- **With its checks.** A pull request merges only when the checks the
  ruleset requires have passed and its review threads are resolved.
- **A person is responsible for every merge.** The maintainer approves
  each change that reaches `main` and answers for it, also when an agent
  carries out the merge on the maintainer's instruction. While there is
  only one maintainer, the ruleset asks for no second person's approving
  review. What a change must have besides the maintainer's approval, its
  tests and checks, is in
  [CONTRIBUTING.md](CONTRIBUTING.md#before-opening-a-pull-request).
- **By its risk.** How much review a change needs, and when the maintainer's
  own approval of the decision is recorded, is in
  [Reviewing a change by its risk](docs/engineering/review.md).

## Releases

The maintainer releases. Only the repository's administrator can create a
version tag; the **Release** workflow builds the release from the tag in
CI, never on a machine, and makes a draft that the maintainer reads and
publishes ([Releasing](CONTRIBUTING.md#releasing)). The web application's
release deployment waits for the maintainer's approval
([web hosting](docs/security/web-hosting.md)).

## Continuity

- **One maintainer, for now.** The intent is to have more than one. While
  there is only one, no one else can merge, release or change the
  repository's settings, and if the maintainer is unavailable, merges,
  releases and security fixes stop.
- **What you can rely on meanwhile.** The licence is [MIT](LICENSE.md), and
  the code, tests, plans and decisions are public, so anyone can fork.

## Changing this page

The maintainer changes it, through a pull request like any other change.
