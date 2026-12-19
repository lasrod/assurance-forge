- **An agent's review follows SCCG 0.12's rules for what a review
  returns.** Each review packet now carries SCCG's instruction and its four
  assessment codes. An agent cites one guideline in each finding, and files
  two findings for two problems under one guideline. It marks a pass as
  having found nothing only when every guideline in it found nothing or
  does not apply. A guideline it could not judge on the data it was given
  leaves the pass unmarked, and the agent says which guideline and what
  data was missing. Until Assurance Forge records that assessment, the
  pass shows as not reviewed, its node stays "being checked" and a review
  request holding it does not finish: the pass was not fully judged, so
  nothing claims it was. **Cancel review** ends such a request and keeps
  everything filed (#1397).
