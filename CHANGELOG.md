# Changelog

What changes for a user in each release of Assurance Forge. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

From 0.4.0, each GitHub release is to carry its section as its notes, a
step of the release checkpoint (SR15 of
[Security for 1.0](docs/roadmap/security-1-0.md)). A
section names each vulnerability the release fixes, with its advisory, and
says under **Upgrading** what the release does to the files of the one
before. A pull request that changes what a user sees adds a fragment in
[`changes/`](changes/README.md), and a release folds them into its section
([CONTRIBUTING.md](CONTRIBUTING.md#pull-requests)), so Unreleased stays
empty here; `cargo xtask changelog` shows what the next release says.

Releases up to 0.3.0-alpha.3 are of the legacy C++ application, now on the
[`cpp` branch](https://github.com/lasrod/assurance-forge/tree/cpp). Their
sections here are their notes in short; the release pages, linked from
each heading, have more for most of them.

## [Unreleased]

### Added

- **Web addresses in a case open.** An http or https address in an
  evidence location, or in a node's drawn name or statement, opens in the
  browser: from Element Properties, the node menu's Open evidence, the
  evidence register, or a click on the canvas, where Ctrl or Cmd with the
  click still selects. The desktop opens only an address the open case
  holds; paths and other schemes stay text (#1038).

- **A refuted challenge can be recorded in the case too.** Refuting a
  challenge in the Review tab offers Also record in the case: its counter
  goal, a second counter goal stating why it does not hold, and the
  challenge's line marked defeated, in one step Undo takes back (#775).

### Changed

- **An agent's questions say "For this session".** The questions that let
  an agent read the case or file in its review offered **Once**, which
  meant for as long as that agent stays connected; they now say **For this
  session**, as the question to let it save does (#1045).

### Fixed

- **The first Down arrow in a list chooses its first item.** In the
  Glossary, Problems and Review lists and the pattern list, with nothing
  chosen yet, Down chose the second item; it now chooses the first, and Up
  the last (DATUM 0.4.0-rc.7, lasrod/datum-ui#140).
- **The welcome page's recent files open by Enter, Space or a click.** The
  arrow keys, Home and End move through the list and open nothing; before,
  the down arrow opened a file and Enter did nothing (#1066).
- **Save As… onto a file with its own recovery copy keeps that copy.** In
  the desktop, the unsaved changes an earlier crash left for the file saved
  over are set aside whole, beside it in `<file>.af/`, before a copy of the
  case is kept there; before, the next change wrote over them (#1062).
- **What an agent files or saves leaves the Undo of your last edit.** The
  status bar says the agent's news beside your edit, and its Undo stays,
  with the focus on it; before, the news replaced both and Enter undid
  nothing (#1075).
- **Focus returns to the diagram after two questions in a row.** In the
  browser, the recovery copy's question and then the question about the
  review kept from the last Save, answered one after the other, left focus
  on the page; it now goes back to the diagram, as after either alone
  (#1071).
- **The menu bar is in a landmark.** It is the window's banner, and the
  welcome page or the open case its main part, so a screen reader that
  moves by landmark reaches everything (#1068).
- **A recent file's folder can be read whole.** On the welcome page of the
  desktop application a recent file's folder wraps instead of being cut,
  and shows the folder without the file's name again; in a narrow window
  the counts give way before the name (#1078).
- **A recent file is heard in parts.** A screen reader hears a recent
  file's name, its folder or when it was opened ("Opened" before the date,
  now also shown), and its counts with a pause between each (#1079).
- **A challenge recorded in the case is never shown recorded by another
  node.** Undoing the recording frees its counter goal's id, and the next
  goal made took it; the finding then showed as recorded by that goal, and a
  refutation as in the case with links to it. While such a node is in the
  case, the challenge is now open and the refutation refuted, not recorded
  in the case; Undo gives the record back (#1092).

### Security

- **The desktop window stays on the application.** A link or a script in
  the page can no longer take the window to another page or open a new
  window; such a request is refused and logged. The Guidelines tab's
  licence link opens in your browser through the application, which opens
  only the product's own addresses that way (#1081).

- **A source file's path with a space in a folder name is precise
  evidence.** EV.4's pre-check took a location such as
  `C:\My Cases\tests\core.rs` for a list, and asked for a section; a list
  of files, or a path followed by prose, is still not one file (#1073).

- **Underlines on the canvas are crisp.** The underlines of web addresses,
  terms, other packages' names and module identifiers sit on whole device
  pixels; on a screen at 100% they spread over two rows and read grey
  (#1082).

- **A web address with `|`, `{`, `}` or `^` in its path opens in the
  desktop application on Windows.** The desktop refused it, as its browser
  engine writes those characters escaped (#1086).

## [0.4.0-alpha.1] - 2026-12-11

0.4.0-alpha.1 is the first release of Assurance Forge rebuilt in Rust, which
replaced the C++ application on `main` on 15 November 2026. It is a new
program: it runs as a desktop application and, new, as a web application,
on the same core. Some of what 0.3.0-alpha.3 did is not in it.

This alpha comes as the desktop packages, unsigned. The web application is
built from the same code and is hosted in a later release.

### Upgrading

- **SACM files open as they are.** A file that 0.3.0-alpha.3 wrote opens
  directly, with no import, or is refused with the reason and the place in
  the file. It is never changed to fit. The GSN identifiers and types it
  recorded are read. Saving writes SACM 2.3 XMI, with what the diagram does
  not show kept.
- **Some nodes are drawn differently.** A node is drawn as the file
  declares it, not by where it sits. An `axiomatic` claim reached as context
  is a Justification, and an asserted claim reached only as context is a
  Goal, which the problem list reports. 0.3.0-alpha.3 drew both as Context.
- **Projects are not opened.** Open the argument's file itself, in the
  project's `arguments/` folder. `af.proj` is not read. Nor is what the
  project kept beside its arguments: the audit log, baselines, snapshots and
  working drafts under `.af/`, `reviews/review-items.af.json` and
  `analysis/confidence.af.json`. Nothing is changed or deleted. Keep
  0.3.0-alpha.3 if you need them.
- **Names in a second language**, which 0.3.0-alpha.3 kept in the tag
  `sacm.import.name`, are kept in the file but not shown.
- **New files beside a case** in the desktop application: a recovery copy
  in `<file name>.af/` while changes are not saved, and `<case>.review.json`
  when you save a review.
- **An agent is set up again**, for af-mcp: the MCP server of 0.3.0-alpha.3
  is gone. An API key that 0.3.0-alpha.3 stored in the system's credential
  store is neither read nor removed.

### Added

- The web application: the same interface in the browser, with the case
  kept on your machine.
- GSN v3's extensions: patterns (multiplicity, optionality, choice, a
  library of pattern files, and using a pattern in a case), modules (away
  elements, public, contracts, module references, modules in separate
  files, the architecture view) and dialectics (challenges, counter
  evidence, defeat).
- Assurance claim points with their confidence arguments, and a second
  parent for a node.
- The evidence register, with each item's location, version and date; the
  claims and evidence register; a glossary that finds its terms in
  statements.
- Review against the Safety Case Core Guidelines: findings, proposals you
  accept or reject, and a report saved beside the case and exported as
  Markdown or CSV.
- Your own AI agent over MCP, in the desktop and the web application: it
  reviews, challenges when asked, and builds a case through proposals. A
  Claude Desktop bundle and a Claude Code plugin carry the server.
- Export as SVG, as one interactive page, or as a kit for a documentation
  website.
- A recovery copy after a crash, recent files, and a new case.

### Changed

- A case is one SACM file, named `.sacm`. The installed desktop
  application opens a `.sacm` file you double-click.
- The application calls no AI provider. A model is reached only through
  your own agent, which you allow, per client, to read and, separately, to file.
- The desktop application comes as an NSIS installer for Windows, a `.deb`
  for Linux and a `.dmg` for macOS, unsigned, with af-mcp inside.

### Removed

- Projects: `af.proj`, the project explorer, and importing a SACM file into
  a project.
- AI profiles, the OpenAI-compatible provider and the built-in AI review,
  with the API key they needed.
- Working drafts and the Draft Changes panel. Proposals take their place.
- The audit register, the history timeline, baselines and snapshots.
- The confidence analysis panel, a prototype.
- The `.zip` and `.tar.gz` archives. The packages above take their place.

### Security

- This release fixes no vulnerability with a published advisory.
- The application stores no API key.
- af-mcp opens case files only in the folders you allow it. An agent reads
  a case only once you allow it, and files only once you allow that too.
- The desktop application's link to agents is open to your user account
  only, and it logs each connection and each grant. The web application
  pairs with an agent by a code it shows you.
- A file is read only up to a size limit.

## [0.3.0-alpha.3] - 2026-11-15

The last release of the C++ application: a working draft listed by element,
who made each change, Away Assumptions and Away Justifications.

## [0.3.0-alpha.2] - 2026-09-22

0.3.0-alpha.1's changes, with the Windows installer and zip it lacked.

## [0.3.0-alpha.1] - 2026-09-19

A per-user Windows installer, Away Goals, projects made from a SACM file,
the evidence register edited, working drafts as SACM documents, and access
to a project granted per MCP session. No Windows download: use
0.3.0-alpha.2.

## [0.2.0-alpha.1] - 2026-08-09

The first release with a SACM 2.3 conformance evidence package.

## [0.1.0-alpha.8] - 2026-04-29

The problems panel, the SCCG guidelines, a first AI review, and Linux and
macOS builds.

## [0.1.0-alpha.7] - 2026-04-28

The project view.

## [0.1.0-alpha.6] - 2026-04-26

A new user interface, and the undeveloped mark.

## [0.1.0-alpha.5] - 2026-04-23

Removing elements.

## [0.1.0-alpha.4] - 2026-04-22

Adding elements.

## [0.1.0-alpha.3] - 2026-04-21

The claims and evidence register and the evidence register as tabs, and a
summary of the file open.

## [0.1.0-alpha.2] - 2026-04-20

Content in two languages.

## [0.1.0-alpha.1] - 2026-04-20

The first release: SACM files viewed.

[Unreleased]: https://github.com/lasrod/assurance-forge/compare/0.4.0-alpha.1...main
[0.4.0-alpha.1]: https://github.com/lasrod/assurance-forge/releases/tag/0.4.0-alpha.1
[0.3.0-alpha.3]: https://github.com/lasrod/assurance-forge/releases/tag/0.3.0-alpha.3
[0.3.0-alpha.2]: https://github.com/lasrod/assurance-forge/releases/tag/0.3.0-alpha.2
[0.3.0-alpha.1]: https://github.com/lasrod/assurance-forge/releases/tag/0.3.0-alpha.1
[0.2.0-alpha.1]: https://github.com/lasrod/assurance-forge/releases/tag/0.2.0-alpha.1
[0.1.0-alpha.8]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.8
[0.1.0-alpha.7]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.7
[0.1.0-alpha.6]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.6
[0.1.0-alpha.5]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.5
[0.1.0-alpha.4]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.4
[0.1.0-alpha.3]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.3
[0.1.0-alpha.2]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.2
[0.1.0-alpha.1]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.1
