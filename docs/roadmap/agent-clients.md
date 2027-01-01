# Agent clients: plugins for each AI tool, with af-mcp kept local (plan)

**Authority: plan, decided.** This page says how a user connects
Assurance Forge to the AI tool they already use: which tools, through which
of each tool's own ways to install, and how af-mcp reaches their machine.
The user decided AC1 to AC5 on 15 December 2026, accepted as proposed. Once
it is built, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md),
"Distribution", and this page is removed.

Tracked in issue #1321. Written on 15 December 2026 against `main` at
`1f049ab3`. It takes over the publishing items of #793 (the marketplace,
the files on a release, the icons); #793 keeps signing. It builds on
milestone 5, step 4 of [review and agents](review-and-agents.md) (RA17,
DI1 to DI15).

## The need

An agent reaches Assurance Forge only through af-mcp, over MCP (RA1). Today:

- af-mcp, the Claude Desktop bundle (`.mcpb`) and the Claude Code plugin
  reach users only inside the desktop installers. A release offers none of
  them on its own, and there is no marketplace.
- A user of the web application installs the desktop application only to
  get af-mcp.
- View ▸ Agents (MCP) gives text to paste for Claude Code, Claude Desktop,
  VS Code and "other". Nothing installs in one step, and Codex, Cursor and
  Gemini are not named.

Each of these tools now has a plugin system, and most of them read the same
skill format. One plugin, written once, can be installed in most of them
with one line or one click.

## What the clients offer

Read from each vendor's own pages on 15 December 2026 (sources at the end).
This changes quickly: step 2 reads them again before anything is built.

| Client | A local server (af-mcp) | Install | Public listing |
|---|---|---|---|
| Claude Code | Loads | `claude plugin install <name> --marketplace <owner/repo>`; also reads a `.mcpb` by path or URL in `mcpServers` | The Claude directory |
| Cowork, in Claude Desktop | Loads when the Cowork session runs on the user's computer. Does not prompt for `user_config`: an option with no default is ignored | Plugins ▸ Add ▸ Add marketplace, or Upload plugin (zip) | The Claude directory, which **no longer accepts local servers as `.mcpb`**: "include it in a plugin bundle" |
| Claude chat (desktop, web, mobile) | Ignored | Not applicable | Not applicable |
| Codex: CLI, and in the ChatGPT desktop app | Stdio in root `mcp.json`, with `${PLUGIN_ROOT}` | `codex plugin marketplace add <owner/repo>`; it also reads `.claude-plugin/marketplace.json` | OpenAI's directory takes a local server only from **approved partners**, marked "Desktop only" |
| ChatGPT on the web | Remote servers only. The Secure MCP Tunnel relays every request through OpenAI | Not applicable | Not applicable |
| ChatGPT desktop, plain chat | A server added in Settings ▸ MCP servers is shared with Codex. An open report (openai/codex#38162) says its tools reach Codex and not plain chat | Not applicable | Not applicable |
| VS Code with Copilot | Loads | `vscode:mcp/install?…` links; agent plugins (Agent Plugins, Copilot and Claude formats), `vscode://chat-plugin/add-marketplace?…` | The MCP gallery, `vscode:mcp/by-name/…` |
| Cursor (its docs are now at docs.grok.com) | Loads | `cursor://anysphere.cursor-deeplink/mcp/install?…`; plugins in the Agent Plugins format | A marketplace, open source only, each version reviewed |
| Gemini CLI, Antigravity | Loads | `gemini extensions install <github url>` picks a release file per system and processor; `agy plugin install`, which can convert a Claude plugin | A gallery crawled from a GitHub topic |

Three facts shape the plan:

- **Skills are shared.** Every client above reads `SKILL.md` (Agent
  Skills). Subagents are Claude's alone.
- **Two manifests, one folder.** Claude reads `.claude-plugin/plugin.json`
  and `.mcp.json`; Codex, ChatGPT desktop, Cursor, VS Code and Copilot CLI
  read Agent Plugins' root `plugin.json` and `mcp.json`. Gemini reads
  `gemini-extension.json`. All three can sit beside one `skills/`.
- **A different binary for each system is not documented anywhere** for
  Claude or Codex plugins. Only `.mcpb` (`platform_overrides`) and Gemini
  (release files named by system) say how.

## Decisions

| # | Decision | Why |
|---|---|---|
| AC1 | **Decided by the user on 15 December 2026.** The clients for 1.0: Claude Code, Cowork in Claude Desktop, Codex (the CLI, and in the ChatGPT desktop app) and VS Code with Copilot, **fully supported**: each has an install line, is tried in the client itself, and is in the user guide. Cursor and Gemini CLI / Antigravity are **best effort**: the same plugin, an install line, no check of their own before a release | Those four reach most users who can run a local server. Cursor and Gemini read the same files at little extra cost, but their products are changing names and formats (Grok Build, Antigravity) |
| AC2 | **Decided by the user on 15 December 2026.** The plugins live in a public repository of their own (proposed: `lasrod/assurance-forge-agents`), written by `cargo xtask distribution` from `distribution/` and pushed only by the Release workflow, from a tag. That repository is the marketplace every client adds. Nothing in it is edited by hand | Adding this repository as a marketplace would clone it with its submodules, and af-mcp's binaries do not belong in it. A repository the release alone writes holds exactly what a tag built |
| AC3 | **Decided by the user on 15 December 2026.** How af-mcp reaches each system from a plugin is chosen after a short trial (step 2), from: the binaries in the plugin repository, one per system and processor; `mcpServers` naming the release's `.mcpb` (Claude); Gemini's release files; a small launcher. The trial runs on Windows, macOS and Linux, in Claude Code, Codex and Cowork, and includes an unsigned binary on macOS | No vendor documents a per-system binary in a Claude or Codex plugin. Guessing would ship a plugin that installs and then fails to start |
| AC4 | **Decided by the user on 15 December 2026.** **Local only.** af-mcp is not hosted, and no tunnel is offered. ChatGPT on the web, plain ChatGPT chat and plain Claude chat reach only remote servers, so they are not supported; the guide points their users to Codex or Cowork on the same desktop application | A remote server, or OpenAI's tunnel, sends the case through a third party: against "no data leaves the machine without the user's explicit consent" and RA1 |
| AC5 | **Decided by the user on 15 December 2026.** Listings: the **Claude directory** (a plugin bundle; it reaches Claude Code and Cowork) and the **MCP Registry** (`server.json`, the `.mcpb` from the release with its SHA-256). Cursor's marketplace if it is cheap. OpenAI's directory only once OpenAI approves Assurance Forge as a partner for "Desktop only" plugins: asking is the maintainer's step, through an OpenAI representative | The Claude directory and the Registry are open to any public repository. OpenAI's is not, for a local server |
| AC6 | **Decided by the user on 24 December 2026**, after [the trial](#2-the-trial-ac3). The plugin repository carries af-mcp for each system, and one command, `server/af-mcp`, starts the right one: `af-mcp.exe` beside it on Windows, a short script that picks the program elsewhere. Connect and the desktop application recognise the plugin, and say the tool is connected by it rather than add a second server | One plugin and one install line for every system, started the same way in Claude Code and Codex. Two servers with the same tools would confuse the agent and its user |

## Steps

### 1. Quick wins

**Built on 16 December 2026** (#1321): what it built is in ARCHITECTURE.md,
"Distribution". Opening each link once in its client, by hand, is left to
the maintainer.

- The Release workflow attaches af-mcp for each system and processor, the
  `.mcpb` and the Claude Code plugin's zip, each in `SHA256SUMS` and with
  its SBOM, as the installers are.
- The web application's (?) on agents links to af-mcp on the release, not
  only to the desktop installers.
- View ▸ Agents (MCP) adds Codex (`codex mcp add assurance-forge -- <path>`),
  Cursor and Gemini. Where a client has an install link (VS Code, Cursor),
  the dialog offers it as a button the shell opens, beside the text to copy.
  The link carries only af-mcp's path and its name.

**Checks:** the release job fails when a file is missing from the release
or from `SHA256SUMS`; `agentSetup` unit tests per client and system; each
link opened once in its client by hand, on Windows.

### 2. The trial (AC3)

The plugin from step 3, made by hand, installed from a scratch repository
in Claude Code, Codex (CLI and the ChatGPT desktop app) and Cowork, on
Windows, macOS (Apple silicon) and Linux. For each client: does af-mcp
start, is it the right binary, does a review run to its end. Also tried:
whether Codex reads `.claude-plugin/plugin.json` on its own, and whether
af-mcp's tools reach plain chat in the ChatGPT desktop app. The vendor pages
in the table above are read again. The result is written here, as AC6,
for the user.

**Checks:** a table of client × system × result, with what was run.

#### Tried on 24 December 2026, in part

With af-mcp of release 0.6.0, in scratch settings folders, without a model:
Claude Code 2.1.322, Codex CLI 0.180.0, Windows 11 and Ubuntu under WSL.
"Starts" means that the client started af-mcp and spoke MCP with it; in
Codex, that it listed af-mcp's 28 tools. The marketplace was a git
repository on the same computer, cloned on Ubuntu.

| Client | Windows x86_64 | Linux x86_64 | macOS arm64 |
|---|---|---|---|
| Claude Code | Starts | Starts | Not tried |
| Codex CLI | Starts | Starts | Not tried |

**One command reaches the right program.** Both manifests name
`server/af-mcp`:

- On Windows, the client starts `server/af-mcp.exe`, which lies beside it.
- On macOS and Linux, `server/af-mcp` is a shell script of a few lines that
  runs `server/<system>-<processor>/af-mcp`, and says so when there is none.

**What the files must say:**

- Claude Code reads `.claude-plugin/plugin.json` and `.mcp.json`, whose
  command starts with `${CLAUDE_PLUGIN_ROOT}/`.
- Codex reads the root `plugin.json` and `mcp.json` only when each names its
  Agent Plugins `$schema`. The command is then `./server/af-mcp`, with no
  variable, as that specification requires. Otherwise it took Claude's
  files, whose variables it does not fill in, and af-mcp did not start.
- Codex reads Claude's `.claude-plugin/marketplace.json`: one is enough.
- Both kinds of file can lie side by side; each client took its own.
- The scripts and programs need their executable bit in git, which a commit
  made on Windows does not set by itself.

**Size:** the three programs are 56 MB, and add about 19 MB to the
repository's history with each release.

**A problem found:** when Assurance Forge Connect or the desktop application
has already set af-mcp up, Claude Code runs the plugin's as well: two
servers with the same tools.

**Not tried:** macOS, with its unsigned program (the Mac is available from
29 December); Cowork; the ChatGPT desktop app; VS Code, Cursor and Gemini;
installing from GitHub itself; an update of the plugin while af-mcp runs;
a review run to its end.

The result is AC6, above. The other choices were a `.mcpb` per system and
Gemini's release files, which each work in one client, and a launcher that
downloads, which would fetch and run a program at start.

### 3. The plugin repository (AC2)

**Built in part on 24 December 2026:** `cargo xtask plugin-repository` writes
the repository for Claude Code and Codex from a release's files, and the
Release workflow makes it as an artifact. Made from release 0.6.0, it was
installed in both on Windows and Linux, and af-mcp started. The shared skills now include build, and the plugin
folder carries
Gemini CLI's extension manifest (#1321). Gemini CLI 0.74.1 tried to load
both Claude agents when installed at the plugin root, and rejected their
tool lists. Installing from `plugins/assurance-forge/server` gives Gemini
the same binaries, notices and skills without those agent files. In an isolated Linux install, Gemini CLI
0.74.1 enabled all three skills and connected to the bundled af-mcp
over stdio. This checked startup only. The marketplace
root is for clients that can select a plugin from a catalogue.

**Left:** the repository itself and the push to it, and the install
lines in the dialog and guide once there is a public source to install
from.

- `cargo xtask distribution` writes one folder:
  - Claude's `.claude-plugin/plugin.json`, `.mcp.json` and `marketplace.json`;
  - Agent Plugins' root `plugin.json`, `mcp.json` and `.agents/plugins/marketplace.json`;
  - `gemini-extension.json`;
  - one `skills/` (review, challenge, build) and Claude's `agents/`;
  - af-mcp for each system, and `server/af-mcp`, as AC6 says.
- No top-level `bin/`: Cowork and Claude chat refuse a plugin that has one.
- Every option has a default, since Cowork does not prompt. The case folder
  defaults to none, which means "only the case open in Assurance Forge".
- The skills work where a client has no subagents: the agent works through
  the passes itself, one after another, as the skill says.
- The Release workflow pushes the folder to the plugin repository, signed
  off, with the tag's name, after the release's files are published.
- The dialog and the user guide give one install line per client: the
  command, or the marketplace to add.

**Checks:**
- `claude plugin validate`, and each manifest checked against its schema, in CI;
- a test that the two manifests name the same server and skills;
- a test that every skill names only tools af-mcp has;
- each AC1 client installs the plugin from the repository and runs a review
  on a sample, by hand, before the first release that carries it.

### 4. Listings (AC5)

The Claude directory: submitted from the plugin repository (a paid plan, a
public repository, its README and licence), reviewed by Anthropic. The MCP
Registry: `server.json` published by the Release workflow. Cursor: if its
review asks for nothing new.

**Checks:** each listing installs the same version as the release.

## What is not done here

- A hosted af-mcp, a tunnel, or any way for a client in the cloud to reach
  a case (AC4).
- Signing af-mcp, the installers and `mcpb sign`: #793.
- OpenAI's directory, until OpenAI approves Assurance Forge as a partner
  (AC5).
- Windsurf and other clients without a plugin format: the dialog's "other"
  setup still covers them.

## Sources

Read on 15 December 2026.

- Claude: [publishing to the directory](https://claude.com/docs/directory/publish),
  [what each surface loads](https://claude.com/docs/plugins/platform-support),
  [plugin marketplaces](https://code.claude.com/docs/en/plugin-marketplaces),
  [the MCPB manifest](https://github.com/modelcontextprotocol/mcpb/blob/main/MANIFEST.md).
- OpenAI: [building plugins](https://developers.openai.com/plugins/build/plugins),
  [desktop-only plugins](https://developers.openai.com/plugins/deploy/desktop-only),
  [submission](https://developers.openai.com/plugins/deploy/submission),
  [the Secure MCP Tunnel](https://developers.openai.com/blog/connect-private-mcp-servers-to-openai-products),
  [ChatGPT and MCP](https://help.openai.com/en/articles/12584461),
  [openai/codex#38162](https://github.com/openai/codex/issues/38162).
- VS Code: [MCP servers](https://code.visualstudio.com/api/extension-guides/ai/mcp),
  [agent plugins](https://code.visualstudio.com/docs/agent-customization/agent-plugins).
- Cursor: [MCP install links](https://docs.grok.com/build/agents-window/mcp/install-links),
  [plugins](https://docs.grok.com/build/agents-window/plugins).
- Gemini: [extensions](https://geminicli.com/docs/extensions/reference/),
  [releasing](https://geminicli.com/docs/extensions/releasing/),
  [Antigravity plugins](https://antigravity.google/docs/cli/plugins).
