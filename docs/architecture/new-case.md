# A new case

Asked for by the product owner on 2 December 2026: "add a way to create a
new assurance case both from the menu and from the start screen". The case
is W51 of the [mapping record](../standards/sacm-gsn-mapping.md#a-new-case),
built from rules decided before. The code cites these decisions by their
numbers.

| | Decision | Why |
|---|---|---|
| NC1 | **What it is**: an `AssuranceCasePackage` holding one `ArgumentPackage` with one top-level Goal, G1, asserted, with an empty name and no statement (W51). `af-gsn::commands::new_case` builds it with libSACM's operations, the Goal by the add from the empty canvas (W8 to W10, W12); `Core::new_case` writes it by the checked write and opens those bytes as a file is opened, so what is open is what a save writes. It opens saved: closing it unchanged asks nothing, and undo back to it is saved again (S3) | One model, built by the commands the editor already has: no template to drift from the reading rules. Nothing is lost until the user writes something |
| NC2 | **Its names** come from the interface, in its language: the file `New case.sacm` (NC6), the case package "New assurance case" and the argument package "Main argument" (「新しいケース.sacm」「新しいアシュアランスケース」「主論証」), which stays apart from a confidence argument's package ("Confidence ACP1", W34). The case package's name is tagged with the interface's language; the argument package's, a module's identifier, has none (W51, #1772). The Goal's text is the author's: none is written | The core sends codes, not sentences; a package the editor makes is named by the frontend (W34, W40, W45). W12 |
| NC3 | **No file**: it opens as a dropped file does. The desktop keeps no path, so Save is Save As… starting at its name (S6), and an agent's answers name the case by it (DL13); it has no recovery copy until it is saved to a path, as a dropped file has none. The browser downloads it under its name and does not list it as a recent file: there is no file to open again. Neither shell keeps a recovery copy of it: the browser keeps copies by file name (R1), and every new case has one name and one content, so a copy under it could be another tab's or one a crash left, offered, discarded or written over as this case's | The shells' existing ways for a case without a path. Found in review: the browser's copy by name would mix new cases |
| NC4 | **Where**: File ▸ New Case, first in the menu, and New case on the welcome page beside Open a file… and Explore an example. A case with changes not saved, or a review with changes not saved to a report, is asked about first, as opening another file is (S8, FI11), once the edits on their way are answered: a field the click left sends its text just before. In the browser, opening, a new case and closing reach the core one at a time, in the order asked (`ui/src/core/inOrder.ts`). **Ctrl+N** (⌘N) only in the desktop window: a browser keeps it for a new window and never hands it to the page, so the browser shows none | A shortcut a menu shows must work |
| NC5 | **An agent** over the link sees it as the open case: a new case is another case, so what was granted goes (DL6), and `status`, `case_overview` and `argument_tree` answer with its name and its one Goal once the user lets the agent read it | One case open at a time, whatever opened it |
| NC6 | **The extension**: a case's file is `.sacm`. A new case is named so (NC2), and the desktop's open and save dialogs offer `sacm` first (`CASE_EXTENSIONS` in af-desktop), so the Windows save dialog adds `.sacm` to a name typed without an extension (the GTK dialog saves the name as typed); the browser's open dialog lists it first. Files named `.sacm.xmi`, `.xmi` or `.xml` still open, and save under their own names: nothing is renamed. The review's report beside either is `<stem>.review.json` (`brake.sacm` and `brake.sacm.xmi` both give `brake.review.json`, RR7, so two such cases in one folder share one report, as `brake.xmi` and `brake.sacm.xmi` did before), and af-mcp's `cases` lists both. The desktop declares `.sacm`, and only it and its own MIME and macOS types, as its file association (`bundle.fileAssociations` in `tauri.conf.json`, held by `.github/scripts/check_tauri_config.py`); the system starts it with the file on the command line, which it opens as `af-desktop FILE` does. No installer is built yet (`bundle.active` is off), so nothing registers the association today; macOS hands the file over in an event (`RunEvent::Opened`) the shell does not take yet; and each file opened from the system starts another process, as `af-desktop FILE` does, with nothing to stop two opening one file and its recovery folder. The last two are for the installer's change to settle | Decided by the product owner on 3 December 2026. A system associates a file with an application by its last extension: `.sacm.xmi` would have the application claim every `.xmi` file, UML models and the rest |

| Code | When |
|---|---|
| AF-NEW-001 | The new case could not be made: a name the interface gave holds a character a file cannot (`cause` AF-EDIT-045), or it did not write and read back (AF-SAVE-002, 003). Nothing is open after it, as after a refused file |

Left out on purpose: a template or a wizard (a case's title, its top goal's
statement, its languages), which the user writes in Element Properties; a
new case from the command line; and a new case started by an agent, which
does not choose what is open (DL11).

A new pattern (File ▸ New Pattern…, W64; pattern templates plan, T1) is made
and opened as NC1 to NC6 make a new case, with the root package abstract and
the pattern's identifier and version as its tagged values (TP2, TP3), and
the same AF-NEW-001. It asks for the pattern's name, identifier and version
first, in a dialog, as a module's name is asked for (W57): a pattern is
known by them in a catalogue, where a case's title is written later. A file
whose roots are all abstract case packages opens as a pattern (R24), in the
pattern editor: the case editor with the uninstantiated mark, the balls and
their labels, and choice (pattern plan G5), added (TP19). The window's title and the status bar say so,
and every message that names the file open says "the pattern" there, by
its `<key>InPattern` form (#838, #848), but the open's phase, shown before
the page knows what the file is.
In a case the core refuses adding them (AF-EDIT-069, W65), from the
interface and from `propose` alike, and the menus offer only their removal
(TP20).

A pattern's description (GSN v3 §1:3.4; pattern templates plan, T2) is
held where TP4 decides, in plain SACM 2.3: the name the root package's
`name`, the intent its `description`, every other topic a tagged value
`assuranceForge.pattern.<topic>` of it, and an element's own participant
text a tagged value `assuranceForge.pattern.participant` of the element
(R33). Pattern Properties, a panel beside Element Properties that a pattern
file alone has and View ▸ Panels lists only then, shows and sets each
topic; Element Properties sets the participant text. Each is one SACM batch
and one undo step (`set_pattern_text`, `TextField::Participant`, W77, W78),
in the interface language as a statement is (W17), and a session command,
so `propose` takes it. In a case the core refuses them (AF-EDIT-090) and
shows a participant text a file holds as text.

A pattern's parameters (pattern templates plan, T3) are the tokens in curly
brackets of its nodes' names, statements and labels, each declared by an
abstract `Term` of its glossary written as the token, whose definition says
what it means (TP5, R34). Pattern Properties lists them, between the
pattern and its description, with Declare on a token no term declares and
Remove on a parameter no text uses; the Problems panel says both, with the
same repairs (AF-GSN-027, 028), and the pattern file's other checks
(AF-GSN-029 to 032). Declaring is one batch and a session command
(`declare_parameter`, W79), so `propose` takes it; the definition is set,
and an unused parameter removed, by the glossary's own commands. In a case
nothing is a parameter, and the core refuses a declaration (AF-EDIT-091).

A pattern is used in a case (pattern templates plan, T4) on a Goal with no
support below it, or on a new top-level Goal: `use_pattern` copies the
pattern file into the case once per identifier and version, as an abstract
package below its root, a **pattern package** (TP14, R35, W80), and builds
the pattern's structure under the Goal, each instance concrete, its tokens
replaced by the answers, numbered by W10 and linked to the copy's element
by `abstractForm` when that is uninstantiated (TP10 to TP13, W81). The copy
keeps every language of the pattern; the nodes built, and the statement the
Goal takes, are in the case's own two languages alone, read before the use
(`EditLanguages::built`, #1222), a text that holds neither as it is. It is
one command and one undo step (`Command::UsePattern`), so `propose` takes
it, carrying the pattern's file text. A pattern package is the pattern's,
read only: the case's diagram, architecture view, checks and numbering
count none of it, its terms are a scope of their own, the GSN checks run
on it alone, offering no repair, and every other command that would change
it is taken back and refused (AF-EDIT-103). A ball under a solid ball's
branch is asked once per instance of the outer one, its count free to differ
for each (T7, §2:8.2.7): each answer names the outer instance by `within`,
and the dialog asks the inner balls in a section per line of the outer
list. A choice is asked by its alternatives, as a hollow ball is (T9,
W86): exactly m for a label "m of n", one at least otherwise, of those
that are built: one chosen whose own ball leaves it out does not count
(#1770); the use
builds the alternatives chosen with all below them and no diamond, and a
wrong count is refused (AF-EDIT-115). A choice under a solid ball is
answered per outer instance (`within`), and one inside an alternative
only where it is chosen. A ball on the line into a choice (G5-Q1, W91) is
asked first, named by the Goal above the choice (`FormBall.choice`), and
the choice once per instance. A review report and a recovery copy keep the
choices answered.

A pattern drawn inside a case is instantiated through a pattern package
(pattern templates plan, T10; TP17, W90). **Instantiate…** is offered on a
node of pattern notation (uninstantiated, a choice, or below a ball) or a
Goal whose branch holds one; `instantiate` finds the Goal the branch hangs
from (the nearest concrete Goal above every node of notation on the way
up), moves what is below it into a new pattern package, identified by the
Goal's identifier at version 1, each element keeping its SACM id and
identifier, with a copy of the Goal as the pattern's top, and uses the
package on the Goal as a use of a copy does, but in every language the
branch holds, its texts being the case's own, as one batch and one undo step
(`Command::Instantiate`, which `propose` takes). The dialog is Use
pattern…'s, its form read from the branch (`branch_pattern`) so its answers
name the case's own ids. The assurance claim points on the branch's lines go
with it, each with its confidence argument, one in a package of its own as
that package, and each instance of a line gets its own (W108, #962), as in any
use of a pattern. A branch the rest of the case names, by a second
parent, a reference, a context on one of its lines or a confidence argument
they share, is refused (AF-EDIT-125), as is one with no notation
(AF-EDIT-123) or no Goal to hang from (AF-EDIT-124); a refusal of the use
takes the move back with it.

The case checks its uses (pattern templates plan, T5). An element whose
`abstractForm` names an element of a pattern package is an **instance**
(R36): Element Properties names its pattern, version and element, and
shows the element in the pattern's diagram. A token its pattern declares,
left in an instance's texts, is a warning (AF-GSN-033): a parameter left
unfilled. A pattern package is removed whole from its Case Explorer row
(`Command::RemovePattern`, W82), refused while an instance names it
(AF-EDIT-106), so that no `abstractForm` is left naming nothing, and
while it holds what is not read (AF-EDIT-108), which would go unseen. A
Goal that stands for the pattern's uninstantiated top is no such
instance: the removal clears its `abstractForm` in the same undo step
(#880).

The pattern library (pattern templates plan, T6; TP9) is the Patterns tab
of the bottom dock. It lists the patterns shipped with the application,
files of the interface's build; in the desktop, each folder the user adds,
kept as the recent files are; and in the browser, the files the user adds,
kept as copies in an IndexedDB database of their own until the user removes
them. A source lists its files with a stamp that changes with their
content; the page asks for a file's text only when it has not read it at
that stamp, and the core reads its summary as it reads a file it opens
(`pattern_summary`), one file a call in the second lane, so the user's
commands and the derived reads go on meanwhile: what is not a pattern is
not listed. Two patterns of one identifier and version whose
content differs, ids aside (TP14), are both marked (§1:3.4.1). Use
pattern… from the tab builds the pattern chosen on the Goal selected, as
from Edit; Open opens it as a pattern.

An agent reads the library over the desktop link and the web link (TP15,
#900). The page reads the library as it starts, again when the window
comes back and when the tab is shown, whether the tab shows or not, and
once the reading settles tells the core each pattern's source (`shipped`,
`folder1`, `folder2`… as the tab lists the folders, or `picked`), its
file's name and its text (`tell_agents_patterns` in the desktop,
`tellAgentsPatterns` in the browser's worker, given again to a worker
started in place of one stopped). No path crosses: the core keys each
pattern `source/name@digest`, the digest being the first 12 hex digits of
the SHA-256 of its text (`Core::set_pattern_library`), so that a key kept
from before never reads another file when the folders are numbered again
or a file changes; it refuses a source or a name that names a place, and
reads no file. `patterns` lists them as
`library`, and `pattern { library }` reads one with its text, which
`usePattern` carries as a file's; on a file af-mcp has none, and a key not
known is AF-MCP-025.

The library is the user's, not the case's, and its folders may hold
patterns that have nothing to do with the case: a client reads it only
when the user ticks **Include my pattern library**, unticked by default,
in the question to read the case (the user's decision of 9 December 2026;
TP15). The choice is kept with the grant to read, for the same sessions,
and goes when the reading does (`af_agent::grants`). Without it `patterns`
lists no library and `pattern { library }` is refused with AF-MCP-026, in
the core's `AgentSide`, before the core is asked: the library's text never
leaves the application. The Agents dialog says which client may read the
library and stops it there (`withdraw_agent_library` in the desktop,
`withdrawAgentLibrary` in the browser's worker); reading the case stays.
The patterns in the case, and the pattern files of af-mcp's own folders,
are read as before.
