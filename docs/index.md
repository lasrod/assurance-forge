# Assurance Forge

Assurance Forge is an open-source tool for building, reviewing and navigating
safety cases. Engineers work in Goal Structuring Notation (GSN); the case is
stored as standard SACM 2.3 XMI.

## Where things stand

Assurance Forge is being rebuilt in Rust. This site describes that work. The
rebuild is an editor, in a desktop application and in the browser: it opens
a SACM 2.3 file, draws its argument as a GSN diagram, edits it with undo and
redo, saves it back to SACM 2.3 XMI, and reviews it against the Safety Case
Core Guidelines, with your own agent over MCP. Releases from 0.4.0-alpha.1
are of the Rust application; those up to 0.3.0-alpha.3 were of the C++ one.

| You want | Go to |
|---|---|
| To try the Rust application | The [quick start](user-guide/quick-start.md): download, check, open, a first case, your agent |
| To install it, set it up and secure it | [Installing, configuring and securing Assurance Forge](security/guide.md) |
| How accessible the interface is | [WCAG 2.2 Level AA: the assessment](accessibility/wcag-2-2-aa.md) |
| The C++ application | [Release 0.3.0-alpha.3](https://github.com/lasrod/assurance-forge/releases/tag/0.3.0-alpha.3). Its documentation is on the [`cpp` branch](https://github.com/lasrod/assurance-forge/tree/cpp/docs). |
| The plan for the rebuild | [Rust rebuild, Phase 0](roadmap/rust-rebuild-phase-0.md) |
| The step that built the viewer | [Milestone 1, step 1: the diagram](roadmap/milestone-1-diagram.md) |
| The problem list | [Milestone 1, step 2: the problem list](roadmap/milestone-1-problems.md) |
| The first editing step | [Milestone 2, step 1: adding elements](roadmap/milestone-2-add-elements.md) |
| Saving | [Milestone 2, step 2: saving](roadmap/milestone-2-save.md) |
| The recovery copy | [Milestone 2, step 3: the recovery copy](roadmap/milestone-2-recovery.md) |
| Moving an element | [Milestone 2, step 4: moving an element](roadmap/milestone-2-move.md) |
| The undeveloped mark, and a repair | [Milestone 2, step 5: the undeveloped mark, and a repair](roadmap/milestone-2-mark-and-repair.md) |
| Challenges | [Milestone 2, step 6: challenges](roadmap/milestone-2-challenges.md) |
| Assurance claim points | [Milestone 2, step 7: assurance claim points](roadmap/milestone-2-acps.md) |
| Defect repair | [Milestone 2, step 8: defect repair](roadmap/milestone-2-repair.md) |
| Registers and guidance | [Milestone 3: registers and guidance](roadmap/milestone-3.md) |
| Terminology | [Milestone 3, step 1: terminology](roadmap/milestone-3-terminology.md) |
| What the rebuild can do today | [The capability file](reference/capabilities.md) |
| The shape of the new code | [`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md) |
| How GSN is expressed in SACM | [SACM to GSN mapping](standards/sacm-gsn-mapping.md) |
| What an agent may do over MCP | [What af-mcp lets an agent do](reference/mcp.md) |
| What the C++ version can do | [Capability matrix](reference/cpp-capability-matrix.md) |

## What is on this site

- **Roadmap.** What was decided for the rebuild and what comes next.
- **Standards.** How GSN maps onto SACM, with the evidence for each mapping, and
  where the two metamodels do not line up. These hold for any implementation.
- **C++ version.** The capability and GSN conformance matrices of the C++
  application as of release 0.3.0-alpha.3. They are the reference for what the
  Rust tool has to match, and they are not maintained here.

The SACM library itself is a separate project:
[libSACM](https://github.com/lasrod/libSACM).
