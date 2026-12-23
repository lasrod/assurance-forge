# From a file to pixels

1. **Open.** The shell reads the bytes (the browser from a file input, a drop
   or a URL; the desktop from a path) and calls `Core::open`.
2. **Parse.** `sacm::xmi::read` reads them strictly. A refusal comes back as a
   code, its arguments, and a line and column; nothing stays open. Otherwise
   the document is validated, and the counts of what the read and the
   validation found are returned with the new revision.
3. **Project.** `af_gsn::view::view(document, language)` derives the GSN view:
   every argument element appears once, as a node, as part of an edge, or as a
   code saying why it is not drawn. A GSN Metamodel file, opened read-only
   (GF-1), is read tolerantly instead, and the view takes two more things
   from the same `Document`, reading only: the GSN attributes libSACM keeps
   with an element as preserved content (`undeveloped` and the rest), drawn
   as the node's decorators and the line's ball; and each element of a
   class SACM 2.3 has none for (a Context, a Choice, an AwayContext), which
   libSACM keeps whole in the package that holds it, drawn as a neutral node
   of that package with its text, whose lines, left as read, are drawn from
   the conclusion to the premise (`af_gsn::metamodel`). Such a node is
   derived, as every node is: no edit reaches it, and the file is never
   written, so there is no second model to keep in step.
4. **Lay out.** On the first `diagram()` request, `af_layout::Engine::layout`
   sizes every node from its measured text, places the nodes along a
   spanning tree of the argument, routes the lines the tree did not place
   around the nodes, and returns the render model: shapes, text lines, decorators,
   lines with their arrowheads, all in CSS pixels at 100%. `af-api` keeps it
   until the language, the text sizes or the fonts change, or a command
   changes the document.
5. **Render.** The frontend asks for the diagram, outline and packages, which
   each carry the revision they belong to, and the diagram its layout
   generation. An answer is shown only if it is of the revision on screen
   and no older a layout than the one shown (`ui/src/review/freshness.ts`): answers
   can come back in any order. `DiagramCanvas` draws the render
   model with Canvas2D (`draw.ts`): only what is in view, with DATUM's colours
   read from its tokens. Hit testing uses the same geometry.

An edit runs the other way. The add menu asks `Core::add_choices` what may
go under a node and why not, `Core::removal` what removing one would
delete, `Core::move_targets` where a node may be moved, and
`Core::connect_targets` where it may be given another parent; `Core::add`,
`remove`, `move_node`, `connect_node`, `undo` and `redo` go to
`af-session`, which applies `af-gsn`'s operations (or, for the glossary,
`af-terms`'s) as one SACM batch, all or none, and makes a new revision. A refusal is a code. The view and diagram are
then derived again and read as at step 5, and the interface keeps its view
where it was.

The interface never computes a position or a size of its own. To change how a
diagram looks, change `af-layout`, and the canvas follows.
