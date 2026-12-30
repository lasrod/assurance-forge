- **An answer to an agent has a size limit.** An answer of `af-mcp` larger than
  1 MiB is not sent, and the agent is told what to ask for instead. When the
  work was done and only its answer is too large, the agent is told that, so
  that it does not do it twice. The size counted is that of the whole line sent,
  the id of the agent's own request in it. Not held to the limit: the answers to
  `initialize` and to the requests for the lists of tools, resources and
  prompts, and a refusal that has to carry back an id of more than 500 KB
  (#1913).
