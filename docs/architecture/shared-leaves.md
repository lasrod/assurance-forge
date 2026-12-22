# Shared leaves

Issue #996, decided by the maintainer on 10 December 2026 after the first
real use (libSACM's security case), where many claims share one Solution and
the lines into it could not be followed. GSN v3 allows an element several
parents (§1:2.2.2); repeats an element "as an exact copy" to continue an
argument on another diagram (§1:2.2.20); says that the same element
"included multiple times ... does not break GSN rules provided they are
indeed identical, and is likely to apply more to contextual elements such as
assumption, justification and context" (§2:8.2.5); and that a line's shape
says nothing of what it means (§2:2.9). The code cites these decisions by
their numbers.

| | Decision | Why |
|---|---|---|
| SL1 | A Solution, Context, Assumption or Justification (an away one too) with nothing under it that two nodes or more use is drawn once under each of them, with the same identifier. Drawing a copy per parent is the default | Decided by the maintainer. No line then crosses the diagram to a shared piece of evidence |
| SL2 | A shared leaf has no line from it, and is reached only by SupportedBy and InContextOf lines from nodes: one that is challenged, challenges, or is reached by a neutral line is drawn once, as before, its challenger beside it | Proposed. A challenger is placed beside what it challenges: beside which copy would be a choice of its own |
| SL3 | A shared Goal or Strategy, with or without a subtree, is drawn once, with its lines (SP10) | Decided by the maintainer: no subtree is repeated |
| SL4 | The copies are made by the layout (`af_layout::copies`), from the view: one SACM element drawn more than once, never a second element. In the view laid out each copy is a node of its own, the lines and points from its parent go to it, and the diagram's nodes and lines get their SACM ids back. Each copy of `DiagramNode` has the element's `id` and the parent it is under, `copy_under`: together they key the node drawn | One model: the view and the case are not changed, and nothing is stored |
| SL5 | Selecting, editing, problem marks, review marks, a proposal's marks, Move, Connect and the menu act on the SACM id, so on every copy at once: selecting one marks all. The menu key opens the menu at the copy last clicked; a node asked for from the Navigator or the Problems panel is shown where a copy is already in view, else at the first. A drag of a copy moves the element, which a node with several parents is refused (AF-EDIT-016, SP9): positions are not stored | Proposed |
| SL6 | View ▸ **Draw shared elements once** draws each shared leaf once, with a line from each parent, as before (`SharedLeaves::Once`; `Core::set_shared_leaves`). Kept per user in the browser, as Development mode is, and given to the core before a file named at start opens; a change lays the diagram out again at the same revision | Decided by the maintainer. A view of the case, never in the file |
| SL7 | The exports draw what the canvas draws: the SVG gives each copy's `<g>` its own id (`af-Sn1`, `af-Sn1-2`); the interactive page lists each copy as a node with the same id, the outline naming the first, its identifier naming the one element, selecting one marking every copy, and a page's `show` drawing every copy of a node it names; a picture's description counts a copy once; a split's off-diagram mark on a shared leaf is on each of its copies | Proposed. One geometry for every picture |
| SL8 | No new mark on the diagram: a copy is drawn as the element is | Decided by the maintainer; no new GSN notation |

The Argument Navigator lists a shared leaf under each parent as before
(SP8): its own row, and references. `af_layout::check` skips only the ends a
line has as drawn, so a line into one copy that crossed another would be
counted.
