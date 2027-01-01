# Security Policy

## Reporting a vulnerability

**Please do not open a public issue for a security vulnerability.**

Report it privately through GitHub's
[Report a vulnerability](https://github.com/lasrod/assurance-forge/security/advisories/new)
form, which creates a draft advisory visible only to the maintainer. If that is
unavailable to you, email **jesper.brannstrom@gmail.com** with `SECURITY` in the
subject line.

Please include, as far as you can:

- What the issue is and where in the code it lives.
- How to reproduce it, ideally with a file or input that triggers it.
- What an attacker could achieve.
- The version or commit you tested.

## What to expect

Assurance Forge is maintained by one person as an open-source project. There is
no security team and no on-call rotation, so response times are best-effort
rather than contractual:

| Stage | Target |
|---|---|
| Acknowledgement of your report | within 7 days |
| Initial assessment | within 14 days |
| Fix or documented mitigation for an accepted issue | by its severity, below |

You will be credited in the advisory and the release notes unless you ask not to
be. If a report is declined, you will be told why.

## Remediation time frames

How soon a vulnerability is fixed, counted from when it is known: reported
here, published in an advisory, or found by the project's own checks. These
apply to what ships (the desktop application, the web application and
`af-mcp`), whether the vulnerability is in Assurance Forge's own code or in a
dependency it ships.

| Severity | Fixed within |
|---|---|
| Critical | 14 days |
| High | 30 days |
| Medium | 90 days |
| Low | the next release |
| An unmaintained dependency, with no known vulnerability | replaced within 6 months, or accepted in writing |

Severity is the advisory's own (GHSA or CVSS), or CodeQL's
`security-severity` for a finding in the code; an unmaintained dependency with
no known vulnerability is not high. What cannot be fixed in its time, such as
a vulnerability waiting on an upstream release, is accepted in writing in the
release's security statement, with its reach, its issue and when it is looked
at again. Dependencies used only to develop and test Assurance Forge, which do
not ship, are updated on a best-effort basis.

These are the project's own targets, decided on 5 December 2026 (SD22 of
[Security for 1.0](docs/roadmap/security-1-0.md#sd22-remediation-time-frames)),
and like the response times above they are best-effort, not contractual.

## The project's own findings

A vulnerability the project finds itself, by its checks, a review or a person
or agent working on the code, is handled as a reported one when someone could
exploit it in what has been released: a release of the desktop application or
`af-mcp`, or the web application as deployed. It goes into a private draft
advisory, not a public issue, and is published with the release that fixes
it. Everything else is a public issue: a gap in hardening, a check not yet
made, a weakness that needs a crash or the user's own action first, a
vulnerability only on `main` that no release or deployment carries, and an
advisory about a dependency that is already public. Decided by the maintainer
on 13 December 2026.

## Supported versions

Only the **latest release** receives security fixes. There are no long-term
support branches, and older releases are not patched
([Versions, compatibility and support](docs/engineering/compatibility.md)).

## Scope

Assurance Forge is a desktop application and a web application that read case
files the user opens, plus an MCP server (`af-mcp`) that the user's own agent
launches. The risks that matter most are about untrusted input, what an agent can
reach, and outbound data.

**In scope**

- Parsing untrusted SACM/XML or project files: crashes, memory-safety faults,
  XML external-entity or billion-laughs style resource exhaustion, path traversal
  when reading or writing project content.
- Silent corruption or misinterpretation of assurance data. The tool must not
  alter the meaning of a safety argument without saying so — a defect here is
  treated with the same seriousness as a memory-safety bug, because a safety case
  that silently changed is a safety problem, not just a data problem.
- Anything that sends user data to an external service without explicit consent,
  including through the MCP server and the link between it and the application.
- An agent reaching more than the user allowed: a case file outside the folders
  given to `af-mcp`, a case open in the application before the user granted it,
  or a change applied without the user accepting it.
- Vulnerabilities in how the project builds or releases its own artifacts.

**Out of scope**

- Vulnerabilities in the bundled third-party dependencies themselves — report
  those upstream. Tell us anyway if Assurance Forge's use of one makes it
  materially worse.
- Attacks requiring an already-compromised machine or an attacker who can already
  write to the user's files.
- Findings from automated scanners with no demonstrated impact.
- Missing hardening that is not exploitable on its own.

## Agents, MCP, and outbound data

Assurance Forge calls no AI provider and stores no API key. It reaches a model
only through the user's own agent over MCP, and that is opt-in:

- `af-mcp` opens case files only inside the folders it was given with `--allow`.
- In the application, Agents (MCP) is off until the user turns it on. Each client
  must be granted reading of each case, and allowed to file findings and
  proposals, by the user in the application.
- An agent's changes are proposals. Nothing is applied until the user accepts it.

See [Review and agents](docs/roadmap/review-and-agents.md) (RA1, RA10, RA11) and
[the desktop link](docs/architecture/agents-on-the-desktop.md) (DL5 to DL7).

A path that sends assurance data anywhere without that consent, or that widens
what a consented action exposes, is a security issue under this policy. Report
it.

## How security is checked

Assurance Forge is measured against OWASP ASVS 5.0 Level 2, the OWASP Top 10
for LLM Applications for the agent side, and OWASP SAMM for how the project
is run. [OWASP: the plan and the self-assessment](docs/security/owasp.md)
says where it stands on each and what is still missing, and
[OpenSSF Best Practices](docs/security/openssf-best-practices.md) answers
the badge's criteria. Every change and a
weekly run are checked by the Security workflow
(`.github/workflows/security.yml`): cargo-deny and osv-scanner on the
dependencies, gitleaks on the history, CodeQL on the Rust and TypeScript
sources, a check of the desktop's content security policy and capabilities,
an SBOM, and OpenSSF Scorecard. Each week the libraries of the latest release
are checked for vulnerabilities found since (`.github/workflows/released.yml`).

## What this policy does not claim

Assurance Forge is not certified, assessed, or approved for use in any
regulatory or safety-qualification process. This policy describes how security
reports are handled; it is not a statement of assurance about the software. See
[Status](README.md#status).
