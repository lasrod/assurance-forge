# A folder of evidence for an agent to build a case from

The fixture of the authoring trial (AU12 of the
[agent authoring plan](../../docs/roadmap/agent-authoring.md)): a small
invented system, the platform doors of a funicular railway, with its
description, its architecture, a hazard log and eight evidence reports in
plain text. An agent reads these files with its own tools and proposes a
safety case from them into a new case in Assurance Forge.

Everything here is invented. It names no real company, product, site or
standard; the requirements it cites are the invented operator's own.

| File | What it is |
|---|---|
| `system-description.txt` | The system, its operation and its boundary |
| `architecture.txt` | Its parts, the safety functions and where each runs |
| `hazard-log.txt` | Four hazards, their causes, mitigations and evidence |
| `evidence/EV-01` to `EV-08` | Test, analysis and trial reports |

`challenge-trial/` is the answer key of the challenge trial (CR13 of the
[challenge round](../../docs/roadmap/challenge-round.md)): the defects
planted in a case built from these files. It is never copied where an agent
reads, and neither is this README.

Two things are in it on purpose, for a reviewer to notice:

- `EV-08` tests a prototype door on firmware 1.4; the system in service runs
  firmware 2.1 on the production door, which `EV-01` tests.
- Hazard H4 has a mitigation but no evidence yet: its verification is open.
