# Roadmap and design records

Each page says what a piece of Assurance Forge is, the decisions behind it
and who made them. A page is written before the work, so it may describe
something not built yet: [the capability file](../reference/capabilities.md)
says what is available today, and
[the milestones on GitHub](https://github.com/lasrod/assurance-forge/milestones)
what is being worked on.

## Direction

- [Rust rebuild: Phase 0 decisions](rust-rebuild-phase-0.md)
- [Security for 1.0](security-1-0.md)
- [GSN v3 coverage](gsn-coverage.md)

## The editor

- [Milestone 1, step 1: the diagram](milestone-1-diagram.md)
- [Milestone 1, step 2: the problem list](milestone-1-problems.md)
- [Milestone 2, step 1: adding elements](milestone-2-add-elements.md)
- [Milestone 2, step 2: saving](milestone-2-save.md)
- [Milestone 2, step 3: the recovery copy](milestone-2-recovery.md)
- [Milestone 2, step 4: moving an element](milestone-2-move.md)
- [Milestone 2, step 5: the undeveloped mark, and a repair](milestone-2-mark-and-repair.md)
- [Milestone 2, step 6: challenges](milestone-2-challenges.md)
- [Milestone 2, step 7: assurance claim points](milestone-2-acps.md)
- [Milestone 2, step 8: defect repair](milestone-2-repair.md)
- [Less text in the interface](ui-text.md)
- [Clickable solutions: opening a web address from the case](clickable-solutions.md)
- [Diagram export: SVG, and an interactive diagram for the web](diagram-export.md)
- [Languages: a case in English and one more language](languages.md)
- [Responsiveness on large cases](responsiveness.md)
- [Rebuilding the samples by hand: finding what a user cannot make](rebuild-testing.md)
- [The interface's views as parts that are added](interface-views.md)

## Registers and guidance

- [Milestone 3: registers and guidance](milestone-3.md)
- [Milestone 3, step 1: terminology](milestone-3-terminology.md)
- [Milestone 3, step 2: the evidence register](milestone-3-evidence.md)
- [Milestone 3, step 3: the CSE register](milestone-3-cse.md)
- [Milestone 3, step 4: the full problem list](milestone-3-problems.md)
- [Milestone 3, step 5: the SCCG guideline catalogue](milestone-3-sccg.md)
- [SCCG 0.12.0: contract 4.0.0](sccg-0.12.md)
- [Claims supported by evidence: a register an assessment can work from](cse-assessment.md)
- [The Problems panel's filters: hiding a kind, not a checker](problem-filters.md)

## Patterns and modules

- [Patterns: multiplicity, optionality and choice](pattern-multiplicity.md)
- [Pattern templates: create, keep and use them](pattern-templates.md)
- [Another version of a pattern a case uses](pattern-updates.md)
- [Modules: away elements first](modular-extension.md)
- [Modules: contract modules and the architecture view](modular-contracts.md)
- [Modules in separate files](modular-files.md)
- [Reading GSN Metamodel files](gsn-metamodel-files.md)
- [Statements written as GSN asks](gsn-statement-form.md)

## Review and agents

- [Milestones 4 and 5: review, and agents over MCP](review-and-agents.md)
- [A review in progress: seeing it, and cancelling it](review-progress.md)
- [What a review still has coming, and what it still holds](review-trust.md)
- [Recommended review: what the application can tell needs a fresh look](recommended-review.md)
- [What a change affects: evidence to look at again](change-impact.md)
- [The challenge round: finding the gaps in a case](challenge-round.md)
- [Milestone 5, step 6: a case built by an agent](agent-authoring.md)
- [Agent clients: plugins for each AI tool, with af-mcp kept local](agent-clients.md)
- [Concise agents: before and after](concise-agents.md)

## Spikes

Short experiments, each with what it found.

- [Canvas spike: findings](../spikes/canvas.md)
- [Desktop shell spike: findings](../spikes/desktop-shell.md)
- [Moving by dragging spike: findings](../spikes/drag-move.md)
- [Moving a challenge spike: findings](../spikes/challenge-move.md)
- [Terms on the canvas spike: findings](../spikes/term-canvas.md)
