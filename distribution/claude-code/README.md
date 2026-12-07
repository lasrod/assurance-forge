# Assurance Forge for Claude Code

Reviews a safety case against the Safety Case Core Guidelines (SCCG) in
[Assurance Forge](https://github.com/lasrod/assurance-forge), a tool for GSN
arguments held as SACM 2.3.

The plugin carries:

- **af-mcp**, Assurance Forge's MCP server, registered as `assurance-forge`;
- the skill **review**, which finds what to review and starts one reviewer
  per pass of the guidelines, one after another;
- the agent **pass-reviewer**, which reads its pass's packet and files
  findings with af-mcp's tools, and has no other tools.

With Assurance Forge open and **View ▸ Agents (MCP)** turned on, af-mcp works
on the case open there. Assurance Forge asks you before an agent reads the
case and before it files anything, and what it files waits in the review for
you to decide. With Assurance Forge closed, af-mcp opens case files read-only
in the folder you choose as the plugin's **Folder of case files**; left
empty, it works only with the application.

Assurance Forge holds no API key and calls no AI service: what the agent
reads goes to the model you use in Claude Code.

Licensed under the MIT licence (`LICENSE.md`); third-party notices in
`THIRD-PARTY-NOTICES.md`.
