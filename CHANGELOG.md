# Changelog

What changes for a user in each release of Assurance Forge. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

From 0.4.0, each GitHub release is to carry its section as its notes, a
step of the release checkpoint (SR15 of
[Security for 1.0](docs/roadmap/security-1-0.md)). A
section names each vulnerability the release fixes, with its advisory, and
says under **Upgrading** what the release does to the files of the one
before. A pull request that changes what a user sees adds a fragment in
[`changes/`](changes/README.md), and a release folds them into its section
([CONTRIBUTING.md](CONTRIBUTING.md#pull-requests)), so Unreleased stays
empty here; `cargo xtask changelog` shows what the next release says.

Releases up to 0.3.0-alpha.3 are of the legacy C++ application, now on the
[`cpp` branch](https://github.com/lasrod/assurance-forge/tree/cpp). Their
sections here are their notes in short; the release pages, linked from
each heading, have more for most of them.

## [Unreleased]

## [0.4.0-alpha.2] - 2026-12-14

### Added

- **The web application has a home, ready to go live.** It is built and
  deployed from this repository: each night's build of `main` to
  `daily.assurance-forge.com` and the latest published release to
  `app.assurance-forge.com`, as static files under a strict content security
  policy, once the maintainer has set up Cloudflare and GitHub. The welcome
  page names the build: its version, its date, its commit, and whether it is
  the daily build (#562).

- **A refuted challenge can be recorded in the case too.** Refuting a
  challenge in the Review tab offers Also record in the case: its counter
  goal, a second counter goal stating why it does not hold, and the
  challenge's line marked defeated, in one step Undo takes back (#775).

- **An agent reads the files a case cites.** Through af-mcp, an agent reads
  the text file a Solution or a Context cites, as the case's content: in
  the desktop application once you allow it in a question of its own (For
  this session, While this case is open or Not now, after which the review
  goes on without the file), and on a case file inside the folders you
  allowed af-mcp. Only text files of at most 1 MiB inside those folders
  are read. A web address, a file outside them, and other formats such as
  PDF or Word are refused, and the agent says it could not read them or
  uses its own tools where you allow it. The web application cannot reach
  your files and refuses it. A challenge now reads the evidence it doubts
  instead of guessing what it might say (#1025).

- **Web addresses in a case open.** An http or https address in an
  evidence location, or in a node's drawn name or statement, opens in the
  browser: from Element Properties, the node menu's Open evidence, the
  evidence register, or a click on the canvas, where Ctrl or Cmd with the
  click still selects. The desktop opens only an address the open case
  holds; paths and other schemes stay text (#1038).

- **A loading screen while the web application starts.** On a first visit
  the page shows the shield, the name and a progress bar from its first
  paint, counts the download of the core and its fonts, then says it is
  starting. After a while with no progress it offers to reload the page, and
  if the core cannot be loaded it says so (#1110).

- **A GSN Metamodel file can be imported as a case.** File ▸ Import GSN
  Metamodel File…, also offered from the Read-only status, makes a SACM 2.3
  case of the file open read-only, saves it as a new file (downloaded in
  the browser) and opens it in its place, editable; the file itself is never
  changed. Each Context is carried as one made here, a choice as the
  editor's choice and an away context as a citation, each listed first. A
  file the import cannot carry exactly, such as one with a Strategy marked
  undeveloped, is refused, each reason listed, and nothing is written
  (#1176).

- **A multiplicity ball before a choice.** In a pattern, the line into a
  choice can carry a solid or a hollow ball, with its label, as GSN draws
  "for each of n items, choose m of the alternatives": set and removed from
  the line's menu, the label in Element Properties, each one undo step. In
  a case it can only be removed. Use pattern… and Instantiate… ask the
  ball first and then the choice once for each item, preview the result and
  build it as one undo step; an agent can propose the same. The diamond of
  a choice no longer shows the uninstantiated triangle, which GSN does not
  draw on a choice (#1188).

- **Set the language of a case's untagged texts.** Most files carry no
  language on their names and statements, so Assurance Forge shows them as
  in no known language. Edit ▸ Set language of untagged texts… gives them
  the language you choose, after showing how many texts it tags and how
  many it must leave, in one step that Undo takes back. Texts that already
  have a language are never changed. An agent can propose the same change
  for you to accept (#1195).

- **Rename a case.** A case made with New Case was called "New assurance
  case" for good, and so was every export of it. Right-click the case in the
  Case Explorer and choose Rename Case…: the explorer and the title of every
  export follow. In a case of two languages you also choose the name's
  language. An agent can propose the same change for you to accept (#1235).

- **Which version you are running is always in view.** The right end of the
  menu bar shows it whatever is open, so a screenshot shows it too: a
  release its version, the daily build its commit, and any other build that
  it is a development build, with both (#1266).

### Changed

- **daily.assurance-forge.com is live**, the web application built from `main` each night it changed and its
  checks passed; app.assurance-forge.com takes the next published release once the maintainer approves its
  deploy (#562).

- **One mark: the blue shield.** The application, its icons and the website
  share one logo, the shield, redrawn as a vector so it is sharp at every
  size. The welcome page draws it; the web application's tab shows it; the
  installers, the window and the taskbar use square icons made from it,
  with a flatter drawing at the smallest sizes. On Linux the AppImage is
  made beside the `.deb` again (#563).

- **An agent is told what every field it sees means.** Each answer field,
  argument and command field af-mcp gives an agent now has a description,
  as the MCP reference shows, and `problems` names the severity `info` as
  the answers give it, not `information` (#592).
- **`problems` refuses a severity or source it does not know.** An agent
  that asks for one, such as `information`, is told so (AF-MCP-011) instead
  of being given an empty list it could read as no such problems (#592).

- **A rejection's note has room to be read back.** The note in Reject proposal is several lines high and Enter
  starts a new line, so a note of two sentences, which is what an agent needs to act on a rejection, stays in
  sight as it is typed (#975).

- **An assumption, a justification and a context can be challenged.** Ask
  an agent to challenge… is offered on them, an agent challenges them as
  it does claims, strategies and evidence, and a challenge of one cites
  SU.1, which the application adds to their review where the Safety Case
  Core Guidelines leave it out. A doubt about an assumption or a context
  is that it may not hold, or for a context that it is too narrow for its
  claim; about a justification, that its rationale is false or is no
  reason for what it justifies. A counter goal is no longer offered
  Ask an agent to challenge…, which its agent could only refuse (#1024).

- **A challenge made while the case is built waits for what is under a
  node.** With When an agent may challenge set to While it builds, the
  agent leaves a node with a proposal you have not yet accepted or rejected
  under it for a later round, and reads a node again once, rather than
  giving up, when the case changed while it was challenging it (#1026).

- **The Review tab lists each finding by its first sentence.** A row is two
  lines: the first sentence of what is wrong, and its id, element,
  guidelines, kind of doubt and status. Who filed it is in its detail. By
  element, the rows stand under each element's heading. The detail gives
  the problem first, then the suggested fix, the guidelines with each short
  rule behind a (?), the elements, with links to the case's elements its
  text names, and its history, collapsed. The Problems panel and Export
  Findings say a finding by the same first sentence; the CSV keeps the
  problem whole beside it (#1031).

- **An agent's questions say "For this session".** The questions that let
  an agent read the case or file in its review offered **Once**, which
  meant for as long as that agent stays connected; they now say **For this
  session**, as the question to let it save does (#1045).

- **A shorter first start of the web application.** The core now downloads
  beside the fonts rather than after them (#1110).

- **A pre-check candidate in Element Properties says only what is wrong.**
  Its words no longer repeat the node selected or the guideline shown under
  them ("Cites a whole artifact with no section, …" above `EV.4`), and a
  finding filed from it starts from the same words, so its row reads
  "Finding F1 on Solution Sn2: Cites a whole artifact …". The Problems
  panel still names both (#1119).

- **The web application starts with less to download.** The two Japanese
  fonts, 6.8 MB of a 10 MB first visit, are now fetched only when the
  interface is in Japanese or a case needs them, and as smaller WOFF2 files.
  A case with Japanese text waits for them before it is drawn, so no node
  changes size once shown; the desktop application is unchanged (#1124).

- **A list goes to the item whose name you type.** In the welcome page's
  recent files and the lists of the Review, Problems and Glossary tabs,
  typing the start of a name moves to the next item that starts with it.
  Japanese in a dialog's title and sentences now breaks between phrases, not
  inside a word (#1168).

- **A confirmation starts on Cancel.** Asked whether to save changes, to
  close without saving the review, or to replace an unsaved review, the
  keyboard starts on Cancel, the choice that loses nothing, rather than on
  the question (#1174).

- **A read-only text in Element Properties starts where a field's text
  does**, and Ask an agent to review says first which request it replaces
  (DATUM 0.4.0; #1246).

### Fixed

- **Typing in one language no longer replaces another.** A statement, a
  pattern's topic, a participant text, a glossary definition or an evidence
  location written in a language its text does not hold is added beside the
  others, tagged with that language; the English, or any other language, is
  kept as it was. A name takes the language it is written in, and Undo brings
  the old one back. A text with no value in the interface language is shown
  in English, else in the first language it has (#837).
- **Each of a case's two languages has its own field.** Element Properties,
  Pattern Properties and the Glossary show a description in English and in
  the case's second language as two fields, one under the other, each named
  by its language; texts in other languages, or in none, are shown under
  them, read only, and kept. A name has a language choice before it, English
  or the second language, applied with the name as one step; changing a
  name's language says which name it replaced, with Undo. The field whose
  text the diagram shows, when that is not the interface language, is marked
  Shown. With the Japanese interface on a case in English alone, the second
  language is Japanese, so Japanese is added beside the English (#837, #523).

- **The Review tab keeps the keyboard's place.** In a narrow dock, Enter on
  a row puts focus on its detail, and Back or Escape puts it back on the
  row. Removing a finding or a proposal leaves focus on the row now in its
  place, and the status line says what was removed; saving or clearing why
  a proposal is proposed is said there too. Escape cancels Resolve…, a
  challenge's ending, Say why… and Remove… (#1054).

- **Save As… onto a file with its own recovery copy keeps that copy.** In
  the desktop, the unsaved changes an earlier crash left for the file saved
  over are set aside whole, beside it in `<file>.af/`, before a copy of the
  case is kept there; before, the next change wrote over them (#1062).

- **The welcome page's recent files open by Enter, Space or a click.** The
  arrow keys, Home and End move through the list and open nothing; before,
  the down arrow opened a file and Enter did nothing (#1066).

- **The menu bar is in a landmark.** It is the window's banner, and the
  welcome page or the open case its main part, so a screen reader that
  moves by landmark reaches everything (#1068).

- **Focus returns to the diagram after two questions in a row.** In the
  browser, the recovery copy's question and then the question about the
  review kept from the last Save, answered one after the other, left focus
  on the page; it now goes back to the diagram, as after either alone
  (#1071).

- **A source file's path with a space in a folder name is precise
  evidence.** EV.4's pre-check took a location such as
  `C:\My Cases\tests\core.rs` for a list, and asked for a section; a list
  of files, or a path followed by prose, is still not one file (#1073).

- **What an agent files or saves leaves the Undo of your last edit.** The
  status bar says the agent's news beside your edit, and its Undo stays,
  with the focus on it; before, the news replaced both and Enter undid
  nothing (#1075).

- **A recent file's folder can be read whole.** On the welcome page of the
  desktop application a recent file's folder wraps instead of being cut,
  and shows the folder without the file's name again; in a narrow window
  the counts give way before the name (#1078).

- **A recent file is heard in parts.** A screen reader hears a recent
  file's name, its folder or when it was opened ("Opened" before the date,
  now also shown), and its counts with a pause between each (#1079).

- **Underlines on the canvas are crisp.** The underlines of web addresses,
  terms, other packages' names and module identifiers sit on whole device
  pixels; on a screen at 100% they spread over two rows and read grey
  (#1082).

- **A web address with `|`, `{`, `}` or `^` in its path opens in the
  desktop application on Windows.** The desktop refused it, as its browser
  engine writes those characters escaped (#1086).

- **Unsaved work set aside by Save As is offered again.** In the desktop
  application, when Save As writes over a file that holds another session's
  unsaved changes, the status line now says they were set aside beside the
  file, and opening that file again offers each copy set aside, newest
  first, to Restore or Discard, after the file's own (#1088).

- **A challenge recorded in the case is never shown recorded by another
  node.** Undoing the recording frees its counter goal's id, and the next
  goal made took it; the finding then showed as recorded by that goal, and a
  refutation as in the case with links to it. While such a node is in the
  case, the challenge is now open and the refutation refuted, not recorded
  in the case; Undo gives the record back (#1092).

- **A counter goal's id is no longer given to a new node.** A recorded
  challenge's counter goal, undone or removed, left its id free, and the
  next goal made took it, also after the case was saved and opened again
  with its report; the finding then showed as recorded by that goal. While
  its review is open, the ids it names are now kept from the nodes
  Assurance Forge numbers: those you add, a challenge recorded and what a
  proposal makes, also after Undo and Redo and each time the case is opened
  with its report (#1094).

- **The first Down arrow in a list chooses its first item.** In the
  Glossary, Problems and Review lists and the pattern list, with nothing
  chosen yet, Down chose the second item; it now chooses the first, and Up
  the last (DATUM 0.4.0-rc.7, lasrod/datum-ui#140; #1095).

- **A row that moves to another element's group keeps the focus.** In the Review tab's By-element order, a
  focused row that moved under another element, as a proposal does when the first element it names leaves the
  case or comes back to it, lost the keyboard focus to the page; it now keeps it, and the arrows go on from it
  (DATUM 0.4.0-rc.8, lasrod/datum-ui#145; #1097).

- **Element Properties says a finding as the Review tab does.** Its Review
  section lists each of the node's findings by the first sentence of what is
  wrong, with its id, guidelines, kind of doubt and status under it. Who
  filed it is in the Review tab's detail (#1098).

- **The Review tab keeps focus when its dock becomes one pane.** Narrowing
  the window or zooming in until the list and the detail are shown one at a
  time shows the one that holds focus, which keeps it, instead of dropping
  focus to the page (#1102).

- **Pre-check candidates read as findings do.** In Element Properties' Review
  section each candidate is its words, then its guideline under them, with
  **File as finding…** set apart as a button at the end of that line, which
  says why while a proposal is previewed (#1103).

- **A finding's row in the Review tab is named by its id.** A screen reader
  says "F2: Two claims in one.", and speech input finds the row by "F2";
  what the row shows is unchanged (#1104).

- **An unsaved copy that cannot be read for a moment is said.** In the
  desktop, a copy an earlier session left beside the file that is there but
  cannot be read just now, such as one held open by another program, is
  said in the status line and offered again the next time the file is
  opened, instead of being passed without a word. When several copies
  cannot be read, the status line says how many, not only the last one's
  reason (#1106).

- **A screen reader reads a dialog's sentences, not the label of a (?) or a
  warning sign.** A dialog with a (?) or a warning sign by its title, such
  as Ask an agent to review… and Add a module reference, each question an
  agent asks, and each question such as restoring unsaved changes, is
  described by the sentences of its paragraphs alone: no longer by such a
  button's label run into a sentence, whether by the title or after the
  sentence, nor by the checkboxes and fields under them (#1113).

- **Unsaved work held open by another program is no longer written over.**
  In the desktop, a file's copy of unsaved changes that an antivirus scan or
  a sync client holds open as the file opens was taken as no copy, and the
  session's next keep or save could write over it or remove it. It is now
  said in the status line and left untouched; once it can be read it is set
  aside, to be offered the next time the file is opened, and the session's
  changes are kept against a crash again (#1116).

- **A finding's id is said once.** A screen reader names a finding in the
  Review tab by its id and summary, and its marks no longer say the id
  again; the id is still shown (#1117).

- **A resize keeps the focus in the panel that had it.** Narrowing the
  window or zooming in until the panels regroup into tabs keeps the focus
  on the same row of the Argument Navigator or the Review tab, and that
  panel is the tab shown, instead of moving the focus to the Element tab.
  A panel moved into a closed dock gives the focus to its button there
  (#1118).

- **The focus ring on a finding's element no longer covers the word before
  it** in the heading of the Review tab's detail (#1120).

- **Copying the pairing code says when it fails.** In the browser's Agents
  (MCP) dialog, a Copy that the browser refuses says so in the status line,
  as the setup's Copy does, and a screen reader hears each Copy button by
  what it copies (#1121).

- **A quick Escape closes the popup beside a control.** The popup that says
  what an edit replaced, with its Undo, stayed open when Escape or a click
  elsewhere came right after it appeared (#1125).

- **An agent's `save_review` answers the same in the desktop application
  as on a file.** Over the desktop link it answered as `save` does, which
  is not the answer the tool lists, so an agent client that checks
  answers against the tool's schema would reject it. It now names the
  case and the report written, as on a file, and in every mode adds the
  save state after (#1129).

- **A short, narrow window keeps the menu bar and the status bar in place.**
  At 640×450, or 1280×900 zoomed to 200%, the panels between the menu bar
  and the status bar scroll when they need more height than the window has;
  before, focusing a row of the Review tab scrolled the whole window, taking
  the menu bar out of it and drawing the status bar over the rows (#1132).

- **A Copy in Agents (MCP) says beside it whether it copied.** The pairing
  code's Copy and each setup's Copy show "Pairing code copied.", "Setup for
  Claude Code copied." or "Could not copy." next to the button, in the
  dialog, where before it was said only in the status line behind it; a
  screen reader hears it once (#1133).

- **A pattern used no longer takes an undone counter goal's id.** A node
  the pattern brings into the case, or its copy of the pattern, could be
  given the id of a counter goal you had recorded and then undone or
  removed; saved and opened again with its report, the finding then read as
  recorded by that node. Its nodes now get ids of their own, and the
  finding stays recorded as gone (#1136).

- **A short window keeps the diagram's room when the dock is closed.** In a window too short for the dock,
  closing the bottom dock left an empty band under the diagram; the diagram now takes the height the dock
  leaves (DATUM 0.4.0-rc.9, lasrod/datum-ui#154; #1137).

- **Agents (MCP) opens without reading out its whole body.** A screen
  reader says the dialog's title, no longer every control, the pairing code,
  the setup and the list of clients as its description (#1139).

- **A long setup in Agents (MCP) scrolls from the keyboard.** The box that
  shows a client's setup is a Tab stop named for it, so the arrow keys
  scroll a long path into view (#1140).

- **A dialog's sections are one level under its title.** In Agents (MCP)
  and the review packet, a screen reader moving by heading meets the
  sections as headings of level 3 under the dialog's level-2 title, no
  longer skipping to level 4 (#1146).

- **Every dialog opens without reading out its whole body.** A screen
  reader says a form's title alone, such as File a finding…, Add term,
  Export the diagram as SVG and the pattern dialogs, no longer every field,
  guideline and list as its description; a dialog with a sentence about it,
  such as the files a save keeps beside it, is described by that sentence
  (#1148).

- **A pre-check candidate already filed says so.** In Element Properties, a
  candidate that an open finding on the node already answers shows "Filed
  as F1" in place of its File as finding… button, so it is not filed twice.
  The focus goes there once the finding is filed (#1150).

- **After a fault in the browser, an agent is told Assurance Forge stopped.**
  When a fault inside Assurance Forge in a web browser may have left the
  open case half changed, an agent's calls were dropped with the link, and
  it was told the page had gone away. Each call is now refused as the
  desktop application refuses it: the agent is told Assurance Forge
  stopped and asked to tell you; load the page again to go on. In both, the
  unsaved changes kept before the fault are left as they were, and offered
  when you open the file again (#1154).

- **Closing Use pattern… puts the keyboard back where it was.** After
  Choose another file…, closing the dialog with Escape or Cancel left the
  focus nowhere on the page; it now returns to the diagram, or wherever it
  was when Use pattern… was chosen (#1157).

- **Instantiate no longer calls a pattern it cannot build a fault.** A
  branch whose top Goal holds content from another tool that Assurance
  Forge keeps without reading was refused as a fault in Assurance Forge;
  it is now refused as a pattern a use does not build, as the same content
  lower in the branch is (#1161).

- **A name in another language is read in that language everywhere.** The
  Argument Navigator, the Case Explorer, the Evidence tab, the Glossary tab
  and a finding's detail in the Review tab mark each name and statement with
  its own language, as Element Properties does, so a screen reader reads a
  German or Japanese name with its own voice; a text in no language is
  marked as unknown (#1171).

- **More places read a name in its own language.** The Claims and evidence
  tab, the away element dialog, the contract table, Export SVG's list of
  nodes to split at, a term, a ball's label and a participant text in
  Element Properties, Use pattern…'s alternatives, labels and descriptions,
  and the words a proposal writes in the Review tab mark each case text
  with its own language, so a screen reader reads it with the right voice
  (#1190).

- **Controls beside a case's text are named by their own words.** In
  Element Properties, Add as Context and the link to a term's Context, and
  a pattern parameter's Declare and Remove, are now named by the words they
  show, with the term or the token as their description, so a speech user
  can say what they read (#1215). The canvas of a pattern's copy, a library
  pattern's actions and an exported diagram's drawing are described by the
  pattern's or the case's name in the same way, and the titles of Use
  pattern… and New Module Inside…, the Patterns tab and a proposal's row
  in the Review tab mark the names they quote with their language (#1190).
  In Japanese, renumbered elements and patterns that clash are listed with
  「、」.

- **Messages read the names they quote in their own language.** The status
  bar's messages that add or remove a term or a category, remove a resource,
  or use, open or remove a pattern, and the Problems panel's sentences that
  quote a resource's name, a term or an acronym, mark that text with its
  own language, so a screen reader reads it with the right voice (#1190).

- **The interactive diagram and the website kit say the language of the
  case's text.** The data they carry now gives each name, statement, row
  label, glossary definition and evidence location its own language, and
  the case's and a module's name in the title theirs, and the viewer marks
  each text with it, and its own words with theirs, so a screen reader
  reads a German name in German on an English page (#1190). A page exported before this
  reads as it did; export it again to have the languages.

- **Use pattern… shows each alternative as it would be built.** Where a
  choice is asked once per instance of a ball above it, its alternatives
  read with that instance's values filled in ("overheating is eliminated by
  design."), no longer with the ball's parameter left as written (#1192).

- **A ball's label on the line into a choice lines up with the choice's
  label.** The two now start at the same place, on the canvas and in an
  exported picture, instead of reading as a ragged pair (#1193).

- **A name typed in a case with two languages is no longer lost** when another
  element is picked while its details are still being read: it is applied to
  the element it was typed for (DATUM 0.4.0, lasrod/datum-ui#199; #1196).

- **The focus comes back to the panel it was in** after the window is made
  small and large again, or zoomed and back, instead of going to the zoom
  field (DATUM 0.4.0, lasrod/datum-ui#200; #1198).

- **A large file opens sooner.** Every file opened was first searched for a
  GSN namespace a byte at a time; a file at the 32 MiB limit spent about
  two seconds in that alone in Firefox. It is now searched in a fraction of
  the time, in the browser and on the desktop (#1202).

- **Agents (MCP) starts on macOS and Linux whatever the length of the home
  folder.** Under a long home folder the desktop's link to agents could not
  start, and said only `link-failed`. Its socket now goes to a short folder
  of the user's alone, `/tmp/assurance-forge-<user id>`, when its usual
  place would be too long; if that folder is not the user's alone, the
  dialog says so (#1204).

- **Use pattern… shows a ball's statement filled in.** A ball's statement
  reads with the values already given, the parameters asked once and those
  of the instance it is asked for ("The contribution of the fuel control
  software to fuel starvation is acceptably managed."), as a choice's
  alternatives do. Only the parameters its own list asks for stay in curly
  brackets (#1213).

- **A dialog's button that cannot be used yet says why.** In dialogs such
  as a new module's, a term's, a pattern's and a finding's, the button is
  reached by Tab and says what is missing, such as "Enter a name". Pressing
  it no longer loses the keyboard focus, whether it is at work or the change
  is refused (#1217).

- **Using a pattern no longer adds its other languages to a case.** Use
  pattern… put every language of the pattern in the case, so a German case
  was offered Japanese in Element Properties and Set language of untagged
  texts… refused German. The nodes it builds are now in the case's own
  languages only, English and its second one; a name, or a text in neither
  of the two, is still kept as the pattern has it. The copy of the pattern
  in the case keeps every language, and no longer counts as the case's own
  text (#1222).

- **The website kit's `index.html` opened from disk says why it shows no
  diagram.** It was an empty page. It now says that the diagram needs a web
  server, gives the command to see it on this computer, and names
  **Interactive Diagram…** as the export that opens with a double-click; the
  export's dialog says the same behind a (?). The command the kit's
  `README.txt` gives now answers this computer alone, not the network
  (#1226).

- **A module's dialog closes when another file opens.** Rename Module… and
  New Module… stayed open while a file that was still being read came in,
  and then changed that file instead (#1235).

- **Japanese lists read as Japanese.** In the Japanese interface, names and
  identifiers listed in a sentence, in a table or in the review report are
  joined with 「、」 instead of a comma, and so are the marks in the exported
  web page. Codes in a field of their own keep the comma (#1239).

- **Repair keeps the keyboard focus while it works.** It is shown at work
  rather than switched off, also when the repair is refused, and in the menu
  of a problem with more than one repair. In Problems, Review and the
  Glossary, a button that waits for the case to be checked now says
  "Checking…" on hover and focus, and to a screen reader (#1241).

- **Closing a dialog gives the keyboard focus back.** After New Module,
  Rename Module, an away element, a module reference or a contract module,
  and after a proposal was accepted or rejected, the focus was lost, and Tab
  began again from the top of the window. It now goes back to what the dialog
  was opened from: the row, the diagram or the button. Where that has gone,
  it goes to what is left of its panel, or else to the diagram. Safari gives
  it back to a button pressed with the mouse too (#1242).

- **Add a term stays open when the window narrows.** At 640 px, or zoomed
  to 200%, the dialog closed with the Glossary tab and what was typed was
  lost (#1243).

- **Enter in a dialog says what is missing.** With a name or a choice still
  to give, Enter in a field moves to the dialog's button, which says what:
  "Enter a name". Before, nothing happened, or the browser said it in its
  own language. A new contract module asks for what to do, "Choose two or
  more modules", instead of stating a rule (#1244).

- **The (?) by a dialog's title stays with its last word**, level with it. It
  could stand alone on the next line, and sat a little low (DATUM 0.4.0,
  lasrod/datum-ui#95; #1246).

- **Escape on a help text opened by pointing at its (?) closes only that
  text.** It closed the dialog around it too, and what was typed there was lost
  (DATUM 0.4.0, lasrod/datum-ui#222; #1246).

- **Text being typed is kept when the window's width changes.** Text typed in
  Element Properties, Pattern Properties or the Glossary and not yet applied
  was lost when a narrower window or a zoom moved or closed the panel. Where
  the panel is still shown, the typing now goes on where it was; where it
  closes, the text is applied, as when the field is left (#1251).
- **Text typed for one case is never applied to the next.** A field left
  while another file was opening could write its text into that file (#1251).

- **In Japanese, a list of lists reads clearly.** What an item of evidence
  supports and what it challenges, what a reference cites, and the roles a
  guideline is reviewed in are set apart with 「；」 instead of a half-width
  semicolon (#1255).

- **The keyboard focus no longer goes to the diagram hidden under the contract
  table** (#1256).
- **A row of the contract table opened with the keyboard keeps the focus**: it
  goes to the diagram, where its element is shown (#1256).

- **Linked files keeps the keyboard focus as a file is read.** It goes on to the
  next file still to be read, or to Close (#1257).

- **"Checking…" no longer moves the buttons beside it** in Problems, the
  Glossary and Review (#1258).

- **What you wrote stays in its field when a panel closes or is drawn
  anew**: prose that was refused is there again, marked, when the panel is
  opened again, and typing on before an edit is answered goes on from what was
  sent instead of the text before it (#1262).

- **What is being checked can still be read**: while a panel says
  "Checking…", its rows keep the contrast text needs, and the note no longer
  moves the Evidence and Claims and evidence tables (#1264).

### Security

- **A longer pairing code for agents in the web application.** The code
  View ▸ Agents (MCP)… shows for your agent is now 26 letters and digits
  (130 bits, up from 80), shown in groups of four with a last of
  two; copy it and give it to your agent as before. af-mcp refuses a code of
  the old 16, so an af-mcp and a web application of different versions do
  not pair: update both (#920).

- **A fault inside Assurance Forge is logged.** When a command in the
  desktop application, or an agent's call, fails on a fault of Assurance
  Forge's own, it is refused as before and is now also written to the
  security event log, or to af-mcp's log, with where in the program it
  failed, never with the case's text. An agent is told the call failed and
  asked to tell you (#920).
- **Integer overflow is checked in release builds.** A number that would
  overflow now stops the command that made it, which is refused and logged,
  instead of carrying on with a wrong value (#920).

- **The desktop window stays on the application.** A link or a script in
  the page can no longer take the window to another page or open a new
  window; such a request is refused and logged. The Guidelines tab's
  licence link opens in your browser through the application, which opens
  only the product's own addresses that way (#1081).

- **af-mcp no longer follows a link to another computer on any path it
  opens.** A case, its review report, or a folder inside an allowed folder
  that is a link to another computer's share is refused before it is
  followed, when a case is listed, opened or its review read or saved, as a
  cited file already was: on Windows, following it would have offered that
  computer your sign-in. A link inside an allowed folder to a file outside
  is now refused alike whether or not that file is there, so it says
  nothing about what lies outside. A case, review report or cited file
  kept in OneDrive and not yet downloaded is read as before (#1123).

- **After a fault, agents can no longer act on the case.** When a fault
  inside Assurance Forge may have left the open case half changed, the
  desktop application already refused your own commands; an agent's calls
  are now refused too, its reads as well as Save, so an agent can neither
  save nor read a case you cannot see. af-mcp does the same after one of its
  own calls fails. The agent is told Assurance Forge stopped and asked to
  tell you; start it again to go on (#1144).

- **An agent is stopped after a batch of findings.** Once an agent has
  filed 50 findings on the case open, a challenge's doubts among them,
  Assurance Forge asks you whether it may file 50 more: Allow lets it go on
  for another batch, and Not now stops its findings until you close or open
  the case again, keeping what it filed. The count is kept for the agent
  across its sessions, so reconnecting does not start it anew. Set the number in View ▸ Agents (MCP)…,
  under **Findings before I am asked**, from 1 to 500 (#1151).

- **A released af-mcp lets in only Assurance Forge's own web sites.** The
  web link takes a page from `app.assurance-forge.com` or
  `daily.assurance-forge.com` alone; a page on the development server's port
  of your computer gets in only with an af-mcp built for development, or
  with `--web-origin` (#1180).
- **af-mcp's log says when, as the desktop's security log does.** Each line
  af-mcp writes to its standard error is now one line of JSON with the time
  in UTC, a code, the agent's name and af-mcp's session: each call answered
  or refused with its code (a path outside the allowed folders, an argument
  refused, a stale state among them), and the web link's pairing and each
  page it refused. It never holds a case's text, the link's token or the
  pairing code. The desktop's security log now records every connection
  af-mcp makes to it, not one a minute, and an agent waiting for your
  decision makes one connection rather than one a second (#1180).

- **The desktop's page is locked down further.** The desktop application's
  page can no longer send a form anywhere or be shown inside another page,
  and a release that would load its page from the development server instead
  of the built interface can no longer be built (#1180).

- **The desktop application connects to nothing outside your computer on
  Windows.** Microsoft's WebView2, which draws its window, asked Edge's
  configuration and update services and a Google DNS service while the
  application was open. Nothing of a case was seen in those requests. The
  application now keeps it from making them, and a check on every change
  holds that (#1225).

## [0.4.0-alpha.1] - 2026-12-11

0.4.0-alpha.1 is the first release of Assurance Forge rebuilt in Rust, which
replaced the C++ application on `main` on 15 November 2026. It is a new
program: it runs as a desktop application and, new, as a web application,
on the same core. Some of what 0.3.0-alpha.3 did is not in it.

This alpha comes as the desktop packages, unsigned. The web application is
built from the same code and is hosted in a later release.

### Upgrading

- **SACM files open as they are.** A file that 0.3.0-alpha.3 wrote opens
  directly, with no import, or is refused with the reason and the place in
  the file. It is never changed to fit. The GSN identifiers and types it
  recorded are read. Saving writes SACM 2.3 XMI, with what the diagram does
  not show kept.
- **Some nodes are drawn differently.** A node is drawn as the file
  declares it, not by where it sits. An `axiomatic` claim reached as context
  is a Justification, and an asserted claim reached only as context is a
  Goal, which the problem list reports. 0.3.0-alpha.3 drew both as Context.
- **Projects are not opened.** Open the argument's file itself, in the
  project's `arguments/` folder. `af.proj` is not read. Nor is what the
  project kept beside its arguments: the audit log, baselines, snapshots and
  working drafts under `.af/`, `reviews/review-items.af.json` and
  `analysis/confidence.af.json`. Nothing is changed or deleted. Keep
  0.3.0-alpha.3 if you need them.
- **Names in a second language**, which 0.3.0-alpha.3 kept in the tag
  `sacm.import.name`, are kept in the file but not shown.
- **New files beside a case** in the desktop application: a recovery copy
  in `<file name>.af/` while changes are not saved, and `<case>.review.json`
  when you save a review.
- **An agent is set up again**, for af-mcp: the MCP server of 0.3.0-alpha.3
  is gone. An API key that 0.3.0-alpha.3 stored in the system's credential
  store is neither read nor removed.

### Added

- The web application: the same interface in the browser, with the case
  kept on your machine.
- GSN v3's extensions: patterns (multiplicity, optionality, choice, a
  library of pattern files, and using a pattern in a case), modules (away
  elements, public, contracts, module references, modules in separate
  files, the architecture view) and dialectics (challenges, counter
  evidence, defeat).
- Assurance claim points with their confidence arguments, and a second
  parent for a node.
- The evidence register, with each item's location, version and date; the
  claims and evidence register; a glossary that finds its terms in
  statements.
- Review against the Safety Case Core Guidelines: findings, proposals you
  accept or reject, and a report saved beside the case and exported as
  Markdown or CSV.
- Your own AI agent over MCP, in the desktop and the web application: it
  reviews, challenges when asked, and builds a case through proposals. A
  Claude Desktop bundle and a Claude Code plugin carry the server.
- Export as SVG, as one interactive page, or as a kit for a documentation
  website.
- A recovery copy after a crash, recent files, and a new case.

### Changed

- A case is one SACM file, named `.sacm`. The installed desktop
  application opens a `.sacm` file you double-click.
- The application calls no AI provider. A model is reached only through
  your own agent, which you allow, per client, to read and, separately, to file.
- The desktop application comes as an NSIS installer for Windows, a `.deb`
  for Linux and a `.dmg` for macOS, unsigned, with af-mcp inside.

### Removed

- Projects: `af.proj`, the project explorer, and importing a SACM file into
  a project.
- AI profiles, the OpenAI-compatible provider and the built-in AI review,
  with the API key they needed.
- Working drafts and the Draft Changes panel. Proposals take their place.
- The audit register, the history timeline, baselines and snapshots.
- The confidence analysis panel, a prototype.
- The `.zip` and `.tar.gz` archives. The packages above take their place.

### Security

- This release fixes no vulnerability with a published advisory.
- The application stores no API key.
- af-mcp opens case files only in the folders you allow it. An agent reads
  a case only once you allow it, and files only once you allow that too.
- The desktop application's link to agents is open to your user account
  only, and it logs each connection and each grant. The web application
  pairs with an agent by a code it shows you.
- A file is read only up to a size limit.

## [0.3.0-alpha.3] - 2026-11-15

The last release of the C++ application: a working draft listed by element,
who made each change, Away Assumptions and Away Justifications.

## [0.3.0-alpha.2] - 2026-09-22

0.3.0-alpha.1's changes, with the Windows installer and zip it lacked.

## [0.3.0-alpha.1] - 2026-09-19

A per-user Windows installer, Away Goals, projects made from a SACM file,
the evidence register edited, working drafts as SACM documents, and access
to a project granted per MCP session. No Windows download: use
0.3.0-alpha.2.

## [0.2.0-alpha.1] - 2026-08-09

The first release with a SACM 2.3 conformance evidence package.

## [0.1.0-alpha.8] - 2026-04-29

The problems panel, the SCCG guidelines, a first AI review, and Linux and
macOS builds.

## [0.1.0-alpha.7] - 2026-04-28

The project view.

## [0.1.0-alpha.6] - 2026-04-26

A new user interface, and the undeveloped mark.

## [0.1.0-alpha.5] - 2026-04-23

Removing elements.

## [0.1.0-alpha.4] - 2026-04-22

Adding elements.

## [0.1.0-alpha.3] - 2026-04-21

The claims and evidence register and the evidence register as tabs, and a
summary of the file open.

## [0.1.0-alpha.2] - 2026-04-20

Content in two languages.

## [0.1.0-alpha.1] - 2026-04-20

The first release: SACM files viewed.

[Unreleased]: https://github.com/lasrod/assurance-forge/compare/0.4.0-alpha.2...main
[0.4.0-alpha.2]: https://github.com/lasrod/assurance-forge/releases/tag/0.4.0-alpha.2
[0.4.0-alpha.1]: https://github.com/lasrod/assurance-forge/releases/tag/0.4.0-alpha.1
[0.3.0-alpha.3]: https://github.com/lasrod/assurance-forge/releases/tag/0.3.0-alpha.3
[0.3.0-alpha.2]: https://github.com/lasrod/assurance-forge/releases/tag/0.3.0-alpha.2
[0.3.0-alpha.1]: https://github.com/lasrod/assurance-forge/releases/tag/0.3.0-alpha.1
[0.2.0-alpha.1]: https://github.com/lasrod/assurance-forge/releases/tag/0.2.0-alpha.1
[0.1.0-alpha.8]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.8
[0.1.0-alpha.7]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.7
[0.1.0-alpha.6]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.6
[0.1.0-alpha.5]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.5
[0.1.0-alpha.4]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.4
[0.1.0-alpha.3]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.3
[0.1.0-alpha.2]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.2
[0.1.0-alpha.1]: https://github.com/lasrod/assurance-forge/releases/tag/0.1.0-alpha.1
