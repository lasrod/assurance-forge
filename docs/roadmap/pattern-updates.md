# Another version of a pattern a case uses

**Authority: plan, proposed.** This page says how a case that used a pattern
is told that the library holds another version of it, and how the user takes
over what changed, one difference at a time. It is item 7 of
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
Today that is also all it can do: the user is not told, and to take over an
improvement compares two diagrams by eye and types it in, at every instance.

What must hold:

- Nothing in the case changes unless the user accepted that change, having
  seen the text before and after.
- A text the user edited after the use is never replaced as if it were the
  pattern's.
- What the tool cannot tell is said, not guessed.

## What a case holds today

| Known | From |
|---|---|
| The version used, whole | The copy in the case, read only (TP14) |
| Which pattern element a node was made from, when that element is uninstantiated | The node's `abstractForm` (TP12) |
| Which pattern element a node was made from, when that element is concrete | *Not recorded*: its copy carries no link (TP12) |
| The values given, the rows of each list, the options left out | *Not recorded*: only the texts built from them |

So the copy in the case is the base of a comparison of three: the version
used, the version in the library, and the node as it is now. What is not
recorded is read back from the texts where they allow one reading, and
otherwise not claimed.

## Decisions

| # | Question | Options | Recommended | Why |
|---|---|---|---|---|
| PU1 | **When a case is told** | (a) the library holds a pattern with the copy's identifier and another version; (b) only when that version is higher | (a), in the words "Version 1.1 is in the library", never "newer" | The version is a text its author writes (TP3), and no rule orders two of them. A library may hold an older one |
| PU2 | **Where it is told** | (a) the problem list; (b) the copy's row in the Case Explorer, and the pattern in the Patterns panel | (b) | The problem list is about the file, and must say the same on every computer. The library is one user's. A case on an older version is not at fault |
| PU3 | **Which elements of two versions are the same one** | (a) their SACM ids; (b) kind and GSN identifier; (c) likeness of text | (b), each identifier once in each version. Any other element is one removed or one added | The copy may have been given other ids (#1094, #1136). The identifier is what the author and reader see. (c) would guess. A pattern renumbered between versions compares badly, which the page on writing patterns should say |
| PU4 | **Which nodes of the case are compared** | (a) those with an `abstractForm` in the copy; (b) those, and copies of concrete elements found from them; (c) a new record made by each use | (b). A copy of a concrete element is taken as one when it is joined to a found instance by the line the pattern has there, is of the same kind, has the pattern's text unchanged, and no other node fits | (a) misses every concrete context and assumption. (c) helps no case made so far, and TP12 weighed it. A concrete element whose copy was edited cannot be told from the user's own node: it is listed as not found |
| PU5 | **Whether a text was edited** | A node's text is the pattern's when the version used gives it exactly, each token standing for one value; the values are read from it | As stated. More than one reading, a token given two values in one text, or a value that differs from that of the same token in the same row, counts as edited | Counting an untouched text as edited costs a look. The other mistake loses the user's words |
| PU6 | **What is offered** | See [the differences](#the-differences) | As listed there | |
| PU7 | **How the user decides** | (a) all at once; (b) each node; (c) each difference between the versions, for all its untouched instances together, opened to decide a node by itself; an edited node always by itself | (c). Nothing is chosen beforehand; what is left undecided stays as it is | A list of 99 commands makes 99 nodes of one difference. TP11 has no defaults for the same reason |
| PU8 | **What Apply does** | (a) changes only the texts; (b) also copies the library's version into the case and moves links to it | (b), one command and one undo step. The `abstractForm` of a node moves to the new copy when its difference was accepted, or when its element did not change. A node whose difference was refused or left keeps its link to the version used | The link says which element a node conforms to (§8.2). Moving it for a refused change would claim what is not so. Element Properties then names the right version for each node |
| PU9 | **The version used before** | (a) removed when no node names it; (b) left, for the user to remove | (b), by Remove Pattern (T5), which is there and refuses while a node names it | Taking a copy away is a decision of its own, and an auditor may want both |
| PU10 | **Agents** | (a) an agent reads the comparison and proposes the update as one command; (b) it does not | (a), after the dialog. The command carries the library version's text and each decision, and the user accepts it in the Review tab (TP15). The consent to read the library is TP15's | As for a use |

## The differences

| Between the two versions | Node untouched | Node edited |
|---|---|---|
| A text changed | The text now and the text it would get, in each of the case's two languages that changed | The text now, the pattern's old and new text. The user may keep theirs, take the new one, or write another; taking the new one shows theirs as lost |
| A text changed and uses a token the version used did not have | As above, once the value is given; asked for each row when the token is a column | As above |
| An element added below or beside one that is found | A new node at each instance of its neighbour, with its values asked where they are not known | The same: an edit of the neighbour's text does not stand in the way |
| An element removed | Listed, with the node shown in the diagram. Nothing is removed by Apply | Listed |
| A ball, a choice, a line or the kind of an element changed | Listed, with what the version used had. Not applied | Listed |
| The pattern's description changed | Its old and new text, to read. Nothing in the case follows from it | |

A removed element is only listed because support below it may be the user's
own work, and Remove (W18) already shows what goes with a node.

An added element inside a hollow ball or a choice is listed, not offered: it
asks again what the use asked, and the answers are not recorded.

Two more things are always said when there are any: how many of the pattern's
elements were not found in the case, by identifier, and how many differences
were listed and not applied. Neither is called an error.

## Refused

Each with a code, the case as it was:

- the library's pattern is not one a use can build (`AF-EDIT-100` and the
  others of [T4](pattern-templates.md#the-goals));
- the case holds a copy of that identifier and version with other content
  (AF-EDIT-096);
- a node or a copy changed after the comparison was read, so that a decision
  is about a text no longer there.

## The goals

- [ ] **U1. The comparison, read only.** `af-gsn` compares a copy with a
      pattern file and gives the differences, the nodes of each, and what was
      not found. Tested on versions that differ in one thing each, and on
      edited nodes: no edited text is ever given as untouched.
- [ ] **U2. Told, and shown.** The copy's row and the Patterns panel say which
      version the library holds (PU1, PU2), and a dialog shows the comparison.
      Useful by itself: the user sees what changed and where.
- [ ] **U3. Texts applied.** Changed texts decided and applied, the new copy
      and the links (PU7, PU8). One undo step; saved, read back and compared.
- [ ] **U4. Elements added.** New nodes with their values asked.
- [ ] **U5. Agents** (PU10).

## Out of scope

| Left out | Why |
|---|---|
| Updating without being asked | The first thing that must hold |
| Going through several cases at once | One case is open at a time |
| A history of versions, or fetching one | The library is folders of files (TP9) |
| Changing the shape of what was built: balls, choices, lines | The answers of the use are not recorded, and the user may have built on it |
| A record of each use, so that more can be told | TP12 (c). Worth taking up again if U1 finds too little in real cases |

## Open questions

- **Values read back.** Whether the dialog should show the values it read, so
  that the user can see a wrong one before it is put into a new text.
- **A difference refused for good.** It is offered again each time the
  comparison is opened, as nothing records the refusal.
