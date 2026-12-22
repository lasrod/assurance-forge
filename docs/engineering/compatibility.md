# Versions, compatibility and support

**Proposed on 22 December 2026 (#1499), and not in force until the maintainer
has agreed to it.** Until then only what [SUPPORT.md](https://github.com/lasrod/assurance-forge/blob/main/SUPPORT.md)
and [SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md)
say holds. What the maintainer has to decide is [at the end](#for-the-maintainer-to-decide).

For someone deciding whether to depend on Assurance Forge: what stays the same
from one release to the next, what may change, and what is supported.

## Before 1.0

Anything may change in any release, and older formats of the tool's own files
may stop being read. Two things hold already:

- **Your case is a SACM 2.3 file.** It is not in a format of ours, and it can
  be read without Assurance Forge.
- **A case is never changed silently.** What cannot be read with its meaning
  kept is refused, with a reason.

What a release does to the files of the one before is in its section of the
[changelog](https://github.com/lasrod/assurance-forge/blob/main/CHANGELOG.md),
under **Upgrading**.

## From 1.0

A version is `MAJOR.MINOR.PATCH`, as [Semantic Versioning](https://semver.org/)
has it, for the surfaces below. A change that breaks one of them is made only
in a new major version.

| Surface | What is kept within a major version | What breaks it |
|---|---|---|
| **Case files** (SACM 2.3 XMI), with the tagged values Assurance Forge writes ([mapping](../standards/sacm-gsn-mapping.md)) | A case any release of the major version wrote opens in every later one and means the same. Across major versions too | A case that no longer opens, or is read as another argument |
| **Review reports** (`.review.json`) | A later release reads an earlier one's | A report no longer read |
| **MCP**: the tools, their arguments and answers, and the `AF-*` codes ([reference](../reference/mcp.md)) | A tool, an argument, a field and a code keep their name and meaning. New ones may come, so a client ignores a field it does not know | One removed, renamed, made required, or given another meaning |
| **af-mcp's command line** | Its options | An option removed or given another meaning |
| **Findings and claims as files** (`.csv`, Markdown), and the names of the files in a website kit | Their columns and names | One removed or renamed |

**Not kept**, and changed whenever that makes the tool better:

- how a diagram is laid out and drawn, on screen and in an export;
- the wording of the interface, of a check, and of a tool's description;
- which problems a check reports;
- the Rust crates, the WebAssembly module, the page's TypeScript and the link
  between af-mcp and the application, which all belong to one release;
- recovery copies, which the release that wrote them reads;
- settings and window layout.

### Deprecation

What is to go is named in the changelog under **Deprecated**, with what to use
instead, in a minor release before the major version that removes it. A format
that changes comes with a test that reads a file of the format before.

### Going back

Every release stays on GitHub, so an earlier one can be installed again. A case
opens in it as SACM; a review report of a newer format is refused with its
version (AF-REPORT-002) and not changed. Keep cases under version control: it
is the way back that does not depend on us.

## What is supported

| | |
|---|---|
| **Versions** | The latest release. Fixes, security fixes among them, come in the next one; older releases are not patched |
| **An end of support** | A release is supported until the next is published. A platform is dropped in a minor release at the earliest, named under **Deprecated** in the one before |
| **Desktop** | Windows on x64, macOS on Apple silicon, Linux on x64 as a `.deb`. Each release is built, installed and started on GitHub's current image of each system; older versions of a system may work and are not tested |
| **Web** | The current Chromium, Firefox and WebKit (Safari) engines, which the browser tests run in |
| **Answers** | Best effort, by one maintainer. No response times but the targets in SECURITY.md, and no paid support |

## At a release

The release pull request says, for the changes since the last release:

1. which surface above any of them touches, and whether it breaks it;
2. that a break has its entry under **Upgrading** or **Removed**, with what a
   user does, and before that one under **Deprecated**;
3. that a format changed has a test reading the format before;
4. the platforms, if they changed, here and in SUPPORT.md.

## For the maintainer to decide

| | Proposed | Instead |
|---|---|---|
| Case files open across major versions | Yes: a safety case outlives a tool's version | Only within a major version |
| MCP is a kept surface at 1.0 | Yes: other tools are configured against it | "Experimental" for 1.x, free to change |
| Notice before something is removed | One minor release | A time as well, such as six months: a promise one person must keep |
| Fixes for older releases | None | The last minor of the major version before, for a time |
