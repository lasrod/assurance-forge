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
| Fix or documented mitigation for an accepted issue | depends on severity and complexity |

You will be credited in the advisory and the release notes unless you ask not to
be. If a report is declined, you will be told why.

## Supported versions

Only the **latest release** receives security fixes. There are no long-term
support branches, and older releases are not patched.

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
[the desktop link](ARCHITECTURE.md#agents-over-mcp-on-the-desktop) (DL5 to DL7).

A path that sends assurance data anywhere without that consent, or that widens
what a consented action exposes, is a security issue under this policy. Report
it.

## How security is checked

Assurance Forge is measured against OWASP ASVS 5.0 Level 2, the OWASP Top 10
for LLM Applications for the agent side, and OWASP SAMM for how the project
is run. [OWASP: the plan and the self-assessment](docs/security/owasp.md)
says where it stands on each and what is still missing. Every change and a
weekly run are checked by the Security workflow
(`.github/workflows/security.yml`): cargo-deny and osv-scanner on the
dependencies, gitleaks on the history, CodeQL on the Rust and TypeScript
sources, a check of the desktop's content security policy and capabilities,
an SBOM, and OpenSSF Scorecard.

## What this policy does not claim

Assurance Forge is not certified, assessed, or approved for use in any
regulatory or safety-qualification process. This policy describes how security
reports are handled; it is not a statement of assurance about the software. See
[Status](README.md#status).
