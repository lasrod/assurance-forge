# Assurance Forge for Claude Code

Reviews a safety case against the Safety Case Core Guidelines (SCCG),
challenges it and builds one in GSN in
[Assurance Forge](https://github.com/lasrod/assurance-forge), a tool for GSN
arguments held as SACM 2.3.

The plugin carries:

- **af-mcp**, Assurance Forge's MCP server, registered as `assurance-forge`;
- the skill **build**, which turns the sources you name into small
  proposals you can accept or reject in the open case. Try "Build an
  argument for the selected goal from the brake test report. Leave gaps
  undeveloped.";
- the skill **review**, which finds what to review and starts one reviewer
  per pass of the guidelines, one after another, or, for more than ten
  nodes, one that reviews many nodes at a time;
- the agent **pass-reviewer**, which reads its pass's packet and files
  findings with af-mcp's tools, and has no other tools;
- the agent **batch-reviewer**, which judges all passes of many nodes, with
  the same kind of tools and no others;
- the skill **challenge**, which starts one challenger per node of what you
  ask to have challenged;
- the agent **challenger**, which looks for what could make its node fail
  and files each doubt as a finding, in a context that has not seen the
  argument being written.

af-mcp also gives its methods as prompts, to every client: `review_node`,
`review_case`, `challenge_node`, `challenge_request`, and `build_case`, GSN's
method for building an argument from your files, one proposal at a time.

With Assurance Forge open and **Agents (MCP)** turned on (Review ▸ Agents…), af-mcp works
on the case open there. Assurance Forge asks you before an agent reads the
case and before it files anything, and what it files waits in the review for
you to decide. With Assurance Forge closed, af-mcp opens case files read-only
in the folder you choose as the plugin's **Folder of case files**; left
empty, it works only with the application.

In an application review, the review skill proposes fixes after each
node's passes when the information available supports them. If a fix
needs your decision or more evidence, the finding explains what is missing.
Ask for “findings only” to skip proposals. Challenges and reviews on a
file never propose edits.

Assurance Forge holds no API key and calls no AI service: what the agent
reads goes to the model you use in Claude Code.

Licensed under the MIT licence (`LICENSE.md`); third-party notices in
`THIRD-PARTY-NOTICES.md`, and the licences of the packages af-mcp is built of
in `PACKAGE-LICENSES.txt`.
