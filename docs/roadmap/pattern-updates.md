# Another version of a pattern a case uses

**Authority: plan, proposed.** This page says how a case that used a pattern
is told that the library holds another version of it, and is shown what
changed and where in the case it matters. Taking the changes over by a
command is not decided here: [what it must answer first](#before-anything-is-applied)
is. It is the first half of item 7 of
[the direction approved](pattern-templates.md#the-direction-approved) for
pattern templates ("telling a case that its pattern changed; applying it
again"). Nothing of it is built.

Tracked in issue #1975. Written on 31 December 2026. It builds on the
[pattern templates plan](pattern-templates.md), whose decisions are cited as
TP1 to TP21, and changes none of them.

## The need

A pattern is improved after cases have used it: a claim is worded more
exactly, an assumption nobody had stated is added, a branch is dropped. The
case holds the version it used (TP14), so nothing changes under the user.
Today that is also all it can do: the user is not told, and finds out what
changed by comparing two diagrams by eye.

What must hold:

- Showing the comparison changes nothing in the case.
- What the tool cannot tell is said, not guessed. A text that fits the
  pattern is not called untouched.

## What a case holds today

| Known | From |
|---|---|
| The version used, whole | The copy in the case, read only (TP14, W80) |
| Which pattern element a node was made from, when that element is uninstantiated | The node's `abstractForm` (TP12) |
| Which pattern element a node was made from, when that element is concrete | *Not recorded*: its copy carries no link (TP12) |
| The values given, the rows of each list, what was left out, which nodes are of one use | *Not recorded*: only what was built |

The copy may differ from the file it came from in its ids, a removed `gid`
and its rewritten label tags. None of these is a difference between versions.

## Decisions

| # | Question | Options | Recommended | Why |
|---|---|---|---|---|
| PU1 | **When a case is told** | (a) the library holds a pattern with the copy's identifier and another version; (b) only when that version is higher; (c) (a), and when it holds the same version with other content | (c). "Version 1.1 is in the library", never "newer"; "Version 1.0 in the library differs from this copy". With several versions, each is listed and the user chooses. Two files of one version that differ are the clash the library already shows, and are not compared. The pattern's name stands beside its identifier | The version is a text its author writes (TP3), and no rule orders two of them. A pattern changed without a new version is met today only as AF-EDIT-096, at the next use. A package made by Instantiate… takes its identifier from a Goal (W90), such as `G1`, and may match a pattern that is another one |
| PU2 | **Where it is told** | (a) the problem list; (b) the copy's row in the Case Explorer, and the pattern in the Patterns panel | (b) | The problem list is about the file, and must say the same on every computer. The library is one user's. A case on another version is not at fault |
| PU3 | **Which elements of two versions are set beside each other** | (a) those with one SACM id; (b) those of one kind with one GSN identifier; (c) (b), with the ids as a check | (b). Both texts are always shown, and the pair is never said to be the same claim. A choice, which has no identifier, is named by the Goal above it, as in W86; a line by its kind and the paired elements at its ends. Any other element is removed or added, one whose kind changed among them | The identifier is what the author and reader see. It can mislead: W10 gives the last one again after its node is deleted, so `G5` may be another claim. The ids are no check on that: a generated id can come back in the same way, and a copy's ids may have been changed (#1094, #1136) with nothing to say so |
| PU4 | **Which nodes of the case a difference concerns** | (a) those with an `abstractForm` naming the element; (b) those, and copies of concrete elements found by their place and text | (b), the two said apart: "made from G2", and "found by its text". An element no node is found for is listed as not found | (a) misses every concrete context and assumption. A node of the user's own with the same text in the same place is found too, so the dialog says how it was found |
| PU5 | **What is said of a node's text** | (a) edited or untouched; (b) whether it fits the version used, with the values that reading gives | (b): **fits**, with the values read; **fits in several ways**; **does not fit**. Each language by itself, of those both the version used and the node hold; a text with no language is read as English, as a use reads it (#1307). Where the Goal that stands for the top does not fit, it is said to have its own statement or an edited one | "Provided the valve is closed, the pump is acceptably safe." fits `{item} is acceptably safe.` with one reading, and is an edit. `{item} {property}.`, in the pattern the application ships, fits any ordinary sentence in several ways. Neither can be called untouched. A Goal keeps its own statement or takes the pattern's (TP10), and which it did is not recorded |
| PU6 | **What is compared** | See [the differences](#the-differences) | All of them | A difference left out would be taken for none |
| PU7 | **Taking a change over** | (a) by the ordinary commands, the dialog showing the node and the new text, which can be copied; (b) a command that applies it | (a) now; (b) once [its questions](#before-anything-is-applied) are answered | Seeing what changed and where is most of the use, and can lose nothing. (b) can lose the user's words or claim a version the case does not follow, in each of the ways listed below |
| PU8 | **Agents** | (a) an agent reads the comparison; (b) it does not | (a), after the dialog, with the consent to read the library that TP15 asks. It proposes changes with the commands it has | As for a use |

## The differences

Between the version used and the one chosen, each with the nodes of the case
it concerns:

| Difference | Shown |
|---|---|
| A name or statement | Both texts in each language that changed. A language that did not change with the other is named, as is one the case has and the version used did not |
| An implementation constraint | Both texts. It is what an instance must satisfy (§8.8), so every instance is listed, whatever its text |
| A parameter's definition or categories | Both, with every node whose pattern text uses the token: the value given may no longer suit |
| A parameter added or removed | Its token and where it is used. A renamed one is one removed and one added |
| An element added | Its text, and the elements it is joined to |
| An element removed | Its text |
| An element's uninstantiated or undeveloped mark, its declaration, its notes | What each version has |
| A ball, its label, a choice | What each version has |
| A line, its description, an assurance claim point on it and the confidence argument below | What each version has |
| The pattern's description | Both texts of each topic. Nothing in the case follows from it |

What a version holds that the comparison does not read is said, by element.
The dialog also gives the number of the pattern's elements not found in the
case, and names them. None of this is called an error.

The nodes are grouped by the Goal that stands for the pattern's top, one group
a use: the nearest one above the node, following the pattern's lines, as a use
may be made below another. A node with no such Goal above it, or with two of
which neither is above the other, is in a group of its own that says so. A concrete top has no link, so its Goal is found from the
elements below it.

A changed claim with support or evidence below it is marked: what supported
the old wording may not support the new one.

## The goals

- [ ] **U1. The comparison.** `af-gsn` compares a copy with a pattern file
      and gives the differences and the nodes of each. A pattern a use could
      not build is compared all the same, except one over the size limit
      (AF-EDIT-146). Its first fixture is the pattern the
      application ships; then versions that differ in one thing each, one
      fixture a row of the table. Tested too: an edited text outside a value
      never fits, a text that fits is never called untouched, and two uses of
      one copy are two groups, one made below the other among them.
- [ ] **U2. Told, and shown.** The copy's row and the Patterns panel say what
      the library holds (PU1, PU2), and a dialog shows the comparison, each
      node a link to it in the diagram. Remove Pattern says that the
      comparison goes with the copy.
- [ ] **U3. Agents read it** (PU8).

After U2 it is tried on real cases: how many texts fit in one way, how many
concrete copies are found, and which differences users take over. That
decides whether a command is worth building.

## Before anything is applied

A command that takes changes over must answer each of these. They came from
the review of this plan, whose first draft had such a command and failed them.

- **An edit read as a value.** The valve example in PU5: with the token moved
  in the new text, the user's condition is garbled or gone. At least: the
  values shown and confirmed, and the words that would be lost marked.
- **Which version a node follows.** If accepting a rewording moves the node's
  `abstractForm` to the new copy, an assumption the user left undecided at the
  same node is never offered again, and the case reads as the new version
  without it. If the link stays, what was accepted is offered twice.
- **Concrete nodes** have no link to move, so nothing records which version
  they follow. W81 also says an instance is never linked again.
- **A link that no longer fits:** an element concrete in one version and
  uninstantiated in the other, or of another kind (SACM-ABS-001).
- **Two uses of one copy.** A new parameter has a value for each use. One
  answer for both puts a false claim in one of them.
- **Two languages.** The English changed and the user's own Japanese left as
  it was: the node then says two things.
- **Added elements:** below a Strategy whose inference takes no new premise
  (W3); a branch whose upper element is refused; one between two that are
  there; one with a ball of its own; support below an undeveloped Goal, which
  develops it (W11).
- **A node moved by hand** to another row's branch, whose neighbours give the
  wrong values.

A record of each use with its values (TP12 (b)) may be what most of these need. It helps no
case made before it.

## Out of scope

| Left out | Why |
|---|---|
| Going through several cases at once | One case is open at a time |
| A history of versions, or fetching one | The library is folders of files (TP9) |
| Saying why a pattern changed | Only its author can. The page on writing patterns should ask for it in the description, and that identifiers are not used again |
