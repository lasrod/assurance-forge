- **An answer to an agent has a size limit.** An answer of `af-mcp` larger than
  1 MiB is not sent, and the agent is told what to ask for instead. The lists of
  what `af-mcp` offers, and a request's own id when it is over 256 KB, are not
  held to this. When the
  work was done and only its answer is too large, the agent is told that, so
  that it does not do it twice (#1913).
