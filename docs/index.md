# Assurance Forge

Assurance Forge is an open-source tool for building, reviewing and navigating
safety cases. Engineers work in Goal Structuring Notation (GSN); the case is
stored as standard SACM 2.3 XMI, so it is never locked into the tool.

[Try the beta in your browser](https://app.assurance-forge.com){ .md-button .md-button--primary }
[Quick start](user-guide/quick-start.md){ .md-button }

![Assurance Forge with its example case open: the argument as a GSN diagram, with the case's structure on the left and the properties on the right](images/assurance-forge.png)

It opens a SACM 2.3 file, draws its argument as a GSN diagram, edits it with
undo and redo, saves it back to SACM 2.3 XMI, and reviews it against the Safety
Case Core Guidelines, with your own agent over MCP. It runs on the desktop and
in the browser, and the case stays on your machine.

The software is in beta: keep copies of the cases you open with it, and please
[report what goes wrong](https://github.com/lasrod/assurance-forge/issues/new/choose).

## Where to go

| You want | Go to |
|---|---|
| To start: download, a first case, your agent | [Quick start](user-guide/quick-start.md) |
| To build a small case step by step | [Your first case](user-guide/first-case.md) |
| To install it, set it up and secure it | [Installing, configuring and securing Assurance Forge](security/guide.md) |
| To know why it did not start in the browser | [When it does not start](user-guide/did-not-start.md) |
| To put a diagram on a website | [A diagram on a website](user-guide/website-kit.md) |
| To see what it can do today | [The capability file](reference/capabilities.md) |
| To know what an agent may do over MCP | [What af-mcp lets an agent do](reference/mcp.md) |
| To know how GSN is expressed in SACM | [SACM to GSN mapping](standards/sacm-gsn-mapping.md) |
| To know how accessible the interface is | [WCAG 2.2 Level AA: the assessment](accessibility/wcag-2-2-aa.md) |
| To know how its security is assessed | [OWASP: the plan and the self-assessment](security/owasp.md) |
| To see what is planned, and why it is built as it is | [Roadmap and design records](roadmap/index.md) |
| To work on the code | [`CONTRIBUTING.md`](https://github.com/lasrod/assurance-forge/blob/main/CONTRIBUTING.md) and [`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md) |

Versions up to 0.3.0-alpha.3 were a C++ application. Its documentation is on
the [`cpp` branch](https://github.com/lasrod/assurance-forge/tree/cpp/docs), and its
[capability](reference/cpp-capability-matrix.md) and
[GSN conformance](reference/cpp-gsn-v3-conformance-matrix.md) matrices are kept
here as a record. The SACM library is a project of its own,
[libSACM](https://github.com/lasrod/libSACM).
