@AGENTS.md

# Claude Code

Everything above is shared with other agents and is changed in `AGENTS.md`.
This is for Claude Code alone.

- Load the `gsn-expert` skill before GSN work.
- Interface work uses DATUM's experts, from the `datum-ui-experts` plugin,
  installed at user scope from a DATUM checkout on the version pinned in
  `ui/package.json`: `claude plugin marketplace add <datum checkout>`, then
  `claude plugin install datum-ui-experts@datum-ui --scope user`. Compare the
  version `claude plugin list` shows with that pin; a pull request that moves
  the pin also updates the plugin.
  - Load the `datum-ui-experts:datum-contract` skill before designing,
    building or reviewing.
  - `datum-ui-experts:ui-interaction-designer` before a new screen or workflow
    is built. Here it proposes and changes nothing.
  - `datum-ui-experts:ui-design-reviewer` on every interface pull request.
  - `datum-ui-experts:ui-accessibility-auditor` where controls or focus change.
