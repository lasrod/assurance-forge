# Assurance Forge for your AI tool

Review a safety case against the Safety Case Core Guidelines, challenge it,
and build one in GSN, with your own agent and
[Assurance Forge](https://github.com/lasrod/assurance-forge).

## Install

**Claude Code**

```
claude plugin install assurance-forge --marketplace lasrod/assurance-forge-agents
```

**Codex**

```
codex plugin marketplace add lasrod/assurance-forge-agents
codex plugin add assurance-forge@assurance-forge
```

**Gemini CLI** (best effort)

From the root of a local copy of this marketplace, install the plugin's
server directory. It includes the three skills and omits the agent
definitions specific to Claude Code. Check the local server
command and permissions before agreeing. If you already configured
af-mcp manually in Gemini CLI, remove that entry before installing.

```
gemini extensions install ./plugins/assurance-forge/server
```

Then start a new session. It runs on Windows and Linux (x86_64), and on
macOS (Apple silicon).

Already connected your tool with **Connect** in Assurance Forge? Then you do
not need the plugin for its tools. Disconnect the tool there before you
install it.

## Use

Open your case in Assurance Forge, choose Review ▸ Agents… and turn on
**Let my agents reach this case**. Then ask your agent, for example:

- "Build an argument for the selected goal from the brake test report.
  Leave any unsupported claims undeveloped."
- "Review the selected node in Assurance Forge."
- "Challenge this goal."

Assurance Forge asks you before an agent reads the case or files anything,
until you allow it always. What it files waits in the review for you to
decide.

## What it holds

- **af-mcp**, Assurance Forge's MCP server, for each system.
- The **build** skill offers small proposals based on the sources you
  choose. Open or create a case in the application first. Only changes
  you accept enter the argument.
- The skills **review** and **challenge**. In Claude Code, each works through
  agents of its own, **pass-reviewer**, **batch-reviewer** and
  **challenger**.

Assurance Forge holds no API key and calls no AI service. What your agent
reads of the case goes to the model you use it with.

In Claude Code, the option **Folder of case files** lets af-mcp open the case
files in one folder while Assurance Forge is closed. Left empty, it works
only with the case open there.

## Licence

MIT (`LICENSE.md`). Third-party notices are in `THIRD-PARTY-NOTICES.md`, and
the licences of the packages af-mcp is built of in `PACKAGE-LICENSES.txt`
under `server/`, for each system.

This repository is written by Assurance Forge's release. Report a problem in
[its issues](https://github.com/lasrod/assurance-forge/issues).
