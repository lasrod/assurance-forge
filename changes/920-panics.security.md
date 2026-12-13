- **A fault inside Assurance Forge is logged.** When a command in the
  desktop application, or an agent's call, fails on a fault of Assurance
  Forge's own, it is refused as before and is now also written to the
  security event log, or to af-mcp's log, with where in the program it
  failed, never with the case's text. An agent is told the call failed and
  asked to tell you (#920).
- **Integer overflow is checked in release builds.** A number that would
  overflow now stops the command that made it, which is refused and logged,
  instead of carrying on with a wrong value (#920).
