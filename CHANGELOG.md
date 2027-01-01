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

## [0.11.0] - 2027-01-02

### Upgrading

- **Cases and reviews from 0.10.0 open as they are.** A Solution you have
  already reviewed shows one guideline more, SU.11, as still to do (#2006).
- **0.10.0 cannot open a review saved with one of these:** an agent's word that
  a finding no longer applies, your confirmation of it, or a proposal that
  answers several findings. Keep a copy of the review if you may go
  back (#1929).
- 0.10.0 opens the cases and the other reviews this release saves, and shows a
  review pass made with the newer guidelines as out of date. It does not restore
  unsaved work that this release kept (#1929).
- If you start `af-mcp` with `--challenges`, take the option out of your agent's
  setup, or `af-mcp` does not start (#1919).
- If a program of yours reads what the MCP tool `review` gives, change it to read
  a proposal's `answers` as a list of finding ids, no longer as one id (#1929).

### Added

- **Find in a safety case.** **Edit ▸ Find…** (**Ctrl+F**, **⌘F** on a Mac)
  opens a panel that searches every element of the case, in all its modules
  and both its languages, and its glossary, modules, findings, proposals,
  problems and pattern packages: an identifier first, then what cites a
  document typed, such as TR-114, then the elements with all the words, then
  those with some of them, then what is spelled nearly as a word found
  nowhere. "Sensors" finds "sensor", and a term's name finds its text in the
  glossary, FMEA say, and the other way round. Each comes with the text it
  was found in, what it lacks and what it stands under. Opening a result
  shows it where it is read, in its module, the Glossary, the Review tab or
  Problems, and keeps the list;
  **F3** goes to the next, and **Back** returns to where you were.
  **Filter** narrows the results by type, state, module, language and what
  stands under an element, each choice with its number of results; with no
  words it lists all that is, say, undeveloped under G4.
  The **⋯** of a result lists what it is connected to: what challenges it,
  what it supports and what supports it, its context, what it cites and what
  else cites the same document, each a click away.
  What is found is marked on the diagram too, in full or, where only some of
  the words were found, with a thin line.
  With nothing found, it says what was searched and what was not (#1918).
- **An agent can search the case.** The new tool `find` gives your agent the
  same search over MCP: where the case speaks of something, or what cites a
  document, with why each is there and what was not looked through. It needs
  what reading the case needs, and nothing more (#1918).

- **An agent reviews many nodes at a time.** An agent asked to review a
  large case reads the guidelines once instead of once for each node, and
  records the results of several nodes together, so the review reads about a
  tenth as much and takes far fewer calls. Every node is still judged on its
  own data, and progress is still shown node by node. In Claude Code, the
  plugin's new batch reviewer does it for more than ten nodes, after telling
  you how it differs from one reviewer per pass (#1924).

- **One proposal can answer several findings.** Your agent names every finding
  its proposal repairs, and accepting the proposal resolves them all. Beside
  the proposal, clear those you want to leave open. If a finding changed after
  you read it, nothing is accepted and you see it as it is now. For agents,
  `review` now gives what a proposal answers as a list, which breaks a client
  that reads one id (#1929).

- **Confirm several findings in one step.** When your agent has said that two
  or more findings no longer apply, **Confirm all…** in the Review tab lists
  each with the agent's reason. Clear those that stay open and confirm the
  rest. Each finding then says that it was confirmed together with others, and
  one **Undo** takes them all back (#1929).

- **An element says who accepted its changes.** Element Properties lists,
  under Review, each accepted proposal that changed the element, with who
  accepted it and when (#1947).

- **A solution's ID on the diagram opens its evidence.** Where the solution's
  location is a web address, its ID is underlined and a click opens the
  address, which is shown when you point at it. Ctrl+click, or ⌘-click on a
  Mac, selects the solution instead. A solution with several addresses has
  them in its menu, as before (#2019).

- **Back and Forward go between diagrams.** After you open a module, a
  confidence argument or an away element's module, your browser's Back button
  returns to the diagram you came from, with what you had selected. In the
  desktop application, press Alt+← and Alt+→, or ⌘[ and ⌘] on a Mac (#2020).

- **An assurance claim point that opens another diagram looks like a link.**
  Its label is underlined when a click opens its confidence argument's own
  diagram (#2022).

- **The web application says what it is to search engines**, with a
  description of its page (#2030).

### Changed

- **A review needs a reviewer's name.** The Review tab says at its top who is
  reviewing; press it to change the name or to choose one already in the
  review. With no name set you are asked for one before a finding, a decision
  or a mark is recorded. Entries recorded earlier with no name stay as they
  are, and what an agent files is recorded as the agent's (#1925).

- **The Review tab shows apart what needs work and what you can confirm.** When
  your agent has said that a finding no longer applies, and its element has not
  changed since, the finding is under **To confirm**, and the tab's name counts
  it apart: "Review (4 + 22 to confirm)". The agent's reason comes first.
  **Confirm and open next** (Ctrl+Enter) closes the finding on that reason and
  goes to the next; **Still applies** keeps it open. If the element has changed
  since, the agent's note is marked out of date and the finding is under
  **Needs work**. A note from an earlier version does not say what the element
  was then: the finding says so, and you can still confirm it. **Undo** takes
  back each of these decisions, the last first. For any other finding,
  **Resolve…** now asks you to write how it was resolved. An earlier version of
  Assurance Forge cannot open a review saved with such a note or confirmation.
  A finding closed on the agent's reason is reopened before it is edited, and an
  exported list says when a statement is the one from when the finding was filed
  (#1929).

- **Five icons are drawn a little differently**: on the welcome page the
  example's book, the new case and each recent file; the bin in Glossary
  and Patterns; the broken link of Stop citing and Stop covering. Each has
  the meaning it had. The icons now come from Lucide 1 (#1932).

- **Accepting a proposal is one press.** **Accept** no longer asks again in a
  dialog, and **Undo** takes it back whole: the proposal is undecided again, and
  the finding it answered is as it was. Accepting several at once still lists
  them first. A new pattern opens at once when it is accepted; **Undo** does not
  take that back, but **Reopen** does. **Undo** never takes back an edit made
  after you pressed it, and says so when it undid nothing (#1949).

- **A long web address is written once.** Under a location, and under an
  element's name and description, Element Properties shows a short link,
  **Open link**, instead of the whole address again. The address is in the
  link's tooltip, and a screen reader says it (#1950).

- **Clearer icons.** New pattern… no longer has the
  Legend's icon, and Challenge on the welcome page no longer looks like
  the (?) of help. The bottom panel is hidden and shown with a panel's
  icon, as those at the sides are. The buttons to a proposal's
  previous and next marked element are arrows, where they looked like a
  menu. A folder of patterns is no longer drawn open. Ask an agent to
  review… in the Overview has the icon every command that asks an agent
  has (#1952).

- **Icons have a thinner line**, DATUM's own, nearer the weight of the text
  beside them (#1952).

- **The Patterns tab says when a pattern can be used and what it leaves open.**
  A pattern's applicability and consequences are shown beside the list, before
  you open or use it. What is wrong with it comes first (#1973).

- **An error has a round mark with a cross**, no longer a filled diamond,
  which in GSN marks an undeveloped element (#1998).
- **A table wider than its panel keeps the column that names each row in
  sight** as it scrolls sideways, and an arrow shows that there is more
  (#1998).

- **Reviews follow SCCG 0.20.0.** Agents now see in the guidelines' own fields
  what challenges an element or its connections and whether each challenge is
  open, answered or has defeated its target, and which claims below it are left
  undeveloped. Evidence that challenges something is reviewed as a challenge
  (SU.11), so a Solution already reviewed shows SU.11 as still to do. The
  automatic checks also read Japanese wording, and no longer take part of a name
  such as `latest_report` for the word itself (#2006).
  When a Solution is cited in another module,
  its review now also shows the claims and strategies it supports or challenges
  there, with their context. A goal's review shows what its copies in other
  modules challenge. A confidence argument that only challenges something keeps
  the context of what it is about (#2011).

- **The name of a module, a contract module or the case is a text field.** With
  nothing selected, Element Properties shows the name of what is open in a
  field you type in, as every other name, instead of a **Rename…** button. The
  Case Explorer's menu still has **Rename Module…** and **Rename Case…**
  (#2000, #2016).

- **The type of an away element and of a counter goal is named as GSN names
  it.** Element Properties says **Away Goal**, **Away Solution**, **Counter
  Goal** or **Counter Evidence**, where it said Goal or Solution (#2018).

- **The square of an assurance claim point is larger**, on the diagram and in
  exported images (#2021).

- **The web application starts sooner on a first visit.** Its core, the
  largest file it downloads, is about a sixth smaller and is fetched as the
  page opens rather than after the application's script, and the loading
  screen is drawn without waiting for the application's style sheet
  (#2026, #2027, #2028).

### Removed

- **The setting When an agent may challenge is gone.** An agent may always
  challenge once you let it file in the review: each challenge is a finding or
  a proposal that waits for you, and the case changes only when you accept a
  proposal or change it yourself. The setting's **When I ask**
  refused a challenge you had asked your agent for, unless you asked for it in
  Assurance Forge. af-mcp's option `--challenges` is gone too: take it out of
  your agent's setup if you added it, or af-mcp does not start (#1919).

- **Add a description is gone.** A node has one description, the one the
  diagram shows. Further descriptions in a file you open are kept, and you can
  still edit and remove them; each now says behind its (?) that the diagram
  does not show it. An agent cannot propose one either (#2017).

### Fixed

- **An import or an export keeps a file made while it is being written.**
  Where nothing had the name you chose as it began, and another program has
  made a file there before it is done, that file is kept and you are told. On
  a disk without hard links, such as exFAT, a moment is left in which it can
  still be replaced (#1904).
- **Two computers saving to one shared folder no longer share a temporary
  file.** Each save now has one of its own (#1904).

- **The menu of a problem gives the focus back to its own row** as it closes,
  and a menu that opens beside another stays inside a narrow window (#1918).

- **Agents never run without your limit on findings.** When **Findings before
  I am asked** cannot be set, agents stay off, and the status bar and
  Agents (MCP) say why.
  Before, agents were turned on with a limit of 50 whatever number was shown
  (#1922).

- **A finding from before a node changed its kind no longer counts as its
  review.** Where a Solution became a Goal, say, an open finding on the
  Solution was shown as the result of a guideline of the Goal that nobody had
  judged, and hid the judgment made since. The finding itself stays open for
  you to resolve (#1924).

- **Accept and open next shows the next proposal sooner when many are open.**
  It waited until every other open proposal had been checked against the
  changed case, one or two seconds with about thirty. Now the next one is
  checked first and shown, and the others are checked after it. **Reject and
  open next** does the same (#1926).

- **A review packet says what a reviewer could not see.** It now has the
  name of a node and of its contexts, so that a definition says what it
  defines; the challenges of the node and of the lines at it, and how each
  stands; the goals below it that are left undeveloped; and which open
  findings are from when the node was of another kind. An agent no longer
  has to look each of them up (#1931).
- **A challenge answered from a circle of challenges is no longer counted
  as unanswered in the Overview.** Two challenges of each other answer
  neither, but what one of them challenges besides is answered (#1931).
- **The Overview no longer takes an old finding for an assessment.** An open
  finding from when the node was of another kind counts as open, but its
  guideline is still to be assessed before the node is Reviewed (#1931).

- **The Overview no longer says Reviewed too early.** An element is Reviewed
  only when every guideline has been judged for it as it is now. A finding
  counts for its own guideline only, and an edit never makes an element
  Reviewed. Elements changed or repaired since their review are now Partly
  reviewed, as in the Review tab (#1942).

- **The last proposal is accepted like the others.** Its button is where
  **Accept and open next** was, and Ctrl+Enter presses it too. The Review tab
  then says that every proposal is decided (#1948).

- **Saving while you write keeps your place.** Ctrl+S (⌘S) in a text field
  saves what is typed and leaves the caret where it was, so you can go on
  writing. Before, the field lost the focus (#1958).

- **Use pattern… has a field for each value of a repeated branch.** Where a
  branch asks two or more values for each instance, they can be typed, and a
  spreadsheet's rows can still be pasted. What each value means is behind a
  (?) (#1967).

- **A refusal to an agent no longer repeats a very long text.** Some malformed
  requests were refused with all that the agent had sent, so the refusal could
  be larger than the 1 MiB an answer may be. Such a text is now cut. The id of
  the agent's own request is still sent back whole (#1978).

- **Numbers in an exported review no longer become links on GitHub.** Pasted in
  an issue or a comment, a text such as `#12` became a link to issue 12 of that
  repository. Such numbers are now shown as code, as web addresses are, and so
  are `GH-12`, commit ids and the numbers of vulnerabilities. A number of seven
  digits or more may be a commit id, so it is shown as code too (#1988).

- **Small accessibility faults.** The buttons to a proposal's previous and
  next marked element, and the bin that removes a row of a pattern's table,
  now show what they do when the keyboard reaches them. The focus ring of
  that bin and of the closed bottom panel's button is no longer cut off,
  and icons have the colour of the words beside them in every contrast
  theme (#1989).

- **One very long text no longer stops an agent's review of many nodes.** A
  Strategy, Solution, Context or other element that is not a goal, with a
  text of about 250 KB or more, made each request for the next nodes fail. It
  is now passed over, and the agent is told that it could not be read (#1995).

- **Undo takes back what you pressed it for, or nothing.** Pressed while a
  decision on a finding was being made, and that decision was then refused, it
  could take back the edit before it. Pressed on the case just before a
  proposal was opened or closed, it could take back a change in the other. It
  now leaves both as they are and says so (#1997).
- **You are told when a saved review says more than the application does.** If
  you saved the review as you accepted a new pattern, and changed the case
  before the save had ended, the proposal was opened again but the file still
  had it as accepted, and nothing said so (#1997).

- **In a high-contrast theme, icons in menus, lists and tables can be seen**,
  and so can the arrow of the column a table is sorted by (#1998).

- **Tables scrolled sideways in a narrow window keep what belongs together.**
  In Cite existing evidence, each row's radio mark stays with its name, which
  is now the first column. In the contract table, each of the four tables
  scrolls by itself, under a heading that stays (#1999).
- **Column headings start where their names do** in the tables that choose one
  row: Add what it covers, and the others when scrolled sideways (#1999).

- **The Overview's table of modules can always be reached.** With the bottom
  panel dragged high, the table was squeezed into a short area or was gone;
  the Overview now scrolls to its end (#2001).

- **An agent that names the nodes it reviews is told how many were passed
  over.** `review_packets` left that number out, where `record_reviews` gave
  it. A list that names a node twice is now refused: an agent that went on
  with the rest of such a list could be given the same node again (#2005).

- **Undo takes back hiding problems.** Undo after **Hide problems like this**
  or **Show again** took back your last edit of the case and left the problems
  hidden. It now takes back the hiding first, and the status line says what was
  undone or redone (#2023).

- **The evidence documents in the Case Explorer open the Evidence tab.** A
  click on that row did nothing. Its kind is now called **Evidence documents**,
  where it said Artifact (#2024).

- **The theme and the language you choose are kept.** Those chosen under
  **View ▸ Appearance** were lost when the page was loaded again or the
  application started anew. They are now kept in the browser, or by the
  desktop application, and the loading screen starts in them too (#2032).

### Security

- **Text in an exported Markdown file stays text.** In a review or the findings
  exported as Markdown, a web address, an e-mail address, `~`, `&`, `$` or
  `@name` from the case or a review was still read as a link or as formatting.
  It is now shown as it is written. An address and an `@name` are shown as code,
  so that they are no link and can be copied (#1913).

- **An answer to an agent has a size limit.** An answer of `af-mcp` larger than
  1 MiB is not sent, and the agent is told what to ask for instead. When the
  work was done and only its answer is too large, the agent is told that, so
  that it does not do it twice. The size counted is that of the whole line sent,
  the id of the agent's own request in it. Not held to the limit: the answers to
  `initialize` and to the requests for the lists of tools, resources and
  prompts, and a refusal that has to carry back an id of more than 500 KB
  (#1913).

## [0.10.0] - 2026-12-30

### Upgrading

- **Cases and reviews from 0.9.0 open as they are**, except a case of more than
  200,000 lines between its elements and assurance claim points, or one whose
  very long texts or ids would be repeated very many times. No ordinary case is
  near either. The files a case cites are held to the same limits together. A
  case you bring past them by hand is saved, but does not open again (#1681).
- An away element that goes through more than 100 interfaces, one after another,
  is drawn neutral, with a problem that says so (#1681).
- 0.9.0 opens the cases and reviews this release saves. It shows a review pass
  made with the newer guidelines as out of date (#1179).

### Added

- **A goal that may say what is required is pointed out.** A goal or a
  counter goal whose text says "shall", "must", "is required to" or "needs to"
  is listed under Problems as a candidate for CL.1: a goal states what holds.
  A requirement quoted inside a longer text is not counted. It is information
  for a reviewer, not an error (#1179).

- The Assurance Forge plugin includes a build skill that proposes small
  changes to a case for you to accept. The generated marketplace also
  includes a local extension for Gemini CLI. (#1321)

- **Add a term as context from the Glossary tab.** Select a goal or
  strategy, then choose a term. You can now add it even when the
  statement does not mention it. (#1328)

- **Show an assurance claim point from its line.** On the diagram, press
  Alt+↑ to select the line above a node, then Shift+F10 and choose
  **Show ACP1** (with the label on your line). This opens the description
  or confidence argument you would see by clicking the square (#1885).

- Before sharing your screen, choose **View ▸ Hide recent files** to hide
  the list on the start page and in **File ▸ Open Recent**. Turn it off
  to see your files again, including copies kept in the browser. (#1899)

### Changed

- **Reviews follow SCCG 0.17.0.** A goal supported directly by other goals
  is now itself asked whether the step from them to it is explained (AR.2),
  in the structure pass; until now only a strategy was. A split that can be
  read from the goals themselves needs no strategy. A structure pass
  marked as having found nothing under SCCG 0.15.0 or earlier is shown as out
  of date (#1179).

- In the browser, the Agents dialog shows how to enable pairing and
  how to avoid running two servers when installing the Claude Desktop
  bundle. After you close the dialog, the status bar keeps the latest
  Copy result even if an earlier request finishes later. (#1465)

- **Tall dialogs keep their title and buttons in view.** In a dialog taller
  than the window, only the text between them scrolls.
- **A corrected search in the finding dialog stays with its results.** The list
  no longer jumps to the guideline already chosen.

- **The status bar says when an agent starts a review or challenge.**
  It shows the node the agent is on, or reading a file for, and how long
  ago the last activity was. A long pause no longer shows a warning
  (#1858).

- **Reviews in the application now ask agents to propose fixes by
  default.** Look under each finding for a proposed change or what the
  reviewer still needs. Ask for “findings only” to skip proposals.
  Challenges and reviews on a file stay findings-only (#1860).

- **Long names in lists have the whole row.** What kind of thing it is goes
  under the name where the two do not fit side by side (#1908).
- **VoiceOver in Safari reads the rows of trees and tables.** It said some of
  them without their name or their cells (#1908).

### Fixed

- **The macOS icon is no longer coloured noise at small sizes.** On a display
  that is not Retina, Finder drew the application's 16 and 32 px icons as
  noise. They are now stored the way macOS reads them (#1112).

- The status bar counts every error and warning hidden by the Problems
  filters, including those on glossary entries and elements outside
  the current diagram. (#1329)

- The evidence pilot now checks that the case and its accepted baseline
  agree on the release and the inputs each report covers. If they differ,
  `cargo xtask assurance` names the mismatch before writing a change file.
  (#1503)

- After Undo in an open proposal, a dependent edit can no longer follow
  a goal’s reused id to its replacement. Make again also protects a
  further description whose text changed since the proposal was made.
  (#1782)

- **Forge rejects a review snapshot of its own SCCG release that counts
  items omitted from a single-valued field.** The evaluation and nightly checks also reject
  incomplete or duplicate assessments, and the evaluation checks the
  packet digest of every completed contract 5 pass (#1835).

- **The Markdown export of a review counts what holds now.** A guideline
  assessed before its element changed is no longer counted as assessed or as
  one that could not be judged; it is still listed, marked "changed since"
  (#1840).

- **Desktop exports can no longer overwrite the open case's review
  report.** When you first save a case dropped into the window, Forge
  also checks relative links from the folder you choose so that the
  save cannot overwrite a file the case cites (#1843).

- **An agent that gives back a packet reference with a field left out is told
  so.** The refusal names the field and says to copy the reference whole.
  Before, it said only that `packet` was wrong, and an agent could send the
  same again until what it had found was lost (#1849).

- **The switch between Overview and Diagram is drawn whole.** Its first corner
  was cut by the rounded edge of the diagram's panel (#1850).

- **A review no longer says what does not hold after a finding is reopened,
  confirmed or removed.** Reopening a finding takes back "nothing found" from
  the pass its guideline is in now, also when SCCG has moved the guideline
  since. **Still applies** is refused for a finding filed when the element was
  of another kind, until it cites another guideline. A challenge recorded in
  the case is not removed while its counter goal is there (#1853).

- **Undo and Redo keep the review and the case together.** Undoing a counter
  goal opens its challenge again, and now also takes back "nothing found" from
  the pass the challenge is in; the status bar says so. A counter goal that
  Undo or Redo brings back brings the finding it was recorded from, if that
  was removed meanwhile (#1854).

- **Saving a case on the desktop cannot overwrite its review report.**
  Save As to the same case under another spelling of the path also keeps
  the report you chose (#1871).

- **Review evaluation checks every guideline for reviewers with `assess`.**
  A single finding no longer completes an entire pass. Judging stops on
  damaged records, and the nightly check rejects empty passes (#1872).

- The browser reports when it could not clear recent files or add or
  remove a library pattern. Opening a recent file whose copy is missing
  removes the stale entry. Reopening a copy no longer restores a file
  cleared or replaced in another tab while it opens. (#1878)

- An out-of-range date no longer stops the start page from showing
  recent files or prevents exporting findings. The unavailable date
  is marked in the interface language. (#1880)

- **Keys used to convert Japanese text stay with the input method.** While
  entering a claim, Escape could discard the draft and F10 could move the
  focus to the menu bar. A conversion key could also apply or save the text
  before it was ready (#1882).

- **Assurance Forge Connect reports the latest setup action.** A slow copy
  could hide a later failure to open an editor. Switching clients now clears
  the previous client's copy confirmation (#1884).

- Cancelling a file open returns keyboard focus to **Open a file…** when
  there is no previous welcome action. On the startup error page, a late
  clipboard refusal no longer moves focus away from the next control or
  replaces a newer copy result (#1888).

- **Open a case by dropping it on the menu bar or status bar.** The
  application used to ignore these drops. If you have unsaved changes,
  it asks before opening the file. (#1890)

- **Tell unnamed reports apart in the Overview.** What changed now shows
  the report ID and the evidence items that cite it. After you decide,
  the status bar identifies the same report. (#1892)

- **The node menu stops offering an old evidence address after an edit.**
  While the Evidence tab catches up, the menu keeps the addresses in the
  node’s current text. It adds the new location when it arrives. (#1893)

- **The keyboard stays on the diagram after a GSN import.** When a case
  took longer to draw, the import dialog could close without giving the
  keyboard back to the diagram (#1896).

- **The zoom buttons explain when you reach the limit.** At 10% or 400%,
  the button that would take you past the limit stays in reach of the
  keyboard and tells you why you cannot zoom further (#1897).

- **Save As… no longer replaces a file made while you save.** Where the name you
  chose was free, and another program makes a file there before the save is
  written, that file stays, and the save says it has changed. The same goes for
  Save Review As… in the desktop application (#1901).
- **A crash after an agent's save no longer brings back older work.** When the
  case was saved and its review could not be, a new recovery copy is kept at
  once, with the case as saved and every finding (#1901).
- **A case opened through a link into another folder now says so.** Its
  references to other files are read from the link's folder and may lead to the
  wrong ones. The desktop application tells you as the case opens (#1901).

### Security

- **A case of a shape known to exhaust memory is no longer opened.** A file with more than
  200,000 lines between its elements, or whose diagram and lists would repeat
  long texts or ids too many times, is refused with a message that says so. Before,
  such a file kept the desktop application busy for a minute or more with
  gigabytes of memory, and could not be opened in a browser. Patterns and
  linked files are held to the same (GHSA-32q3-jhfh-cvgx, #1681).
- **Cancel is heard in cases with very many defeated lines or claim points on
  very long lines**, and they are drawn much faster (#1681).

## [0.9.0] - 2026-12-27

### Upgrading

- A glossary or an evidence package that already has a Japanese name marked as
  English keeps it as it is (#1772).

- **Cases and reviews from 0.8.0 open as they are.** The other way, 0.8.0 does
  not open a review file with an agent's review made in this release, and does
  not offer a recovery copy this release wrote (#1788, #1834).

### Added

- **A review whose passes saw different data says so.** When something around
  an element changes between an agent's passes on it, such as the claim beside
  it, the Checked view and the Markdown export say that its passes were judged
  on different data, and which passes each set of data was for. Every result
  still counts. (#1834)

### Changed

- **Move to Module… asks before it leaves away elements citing what is not
  public.** When the node goes into a module whose interface does not publish
  it, the dialog names the away elements that cite it, and moves it once you
  confirm (#1771).

- **Names that Assurance Forge gives by itself are in the interface's
  language.** In the Japanese interface, a new case and the first glossary or
  evidence package get their Japanese name marked as Japanese, not as English
  (#1772).
- **A name of a module, a glossary or the case no longer decides the case's
  second language**: an English case with a Japanese glossary name stays an
  English case (#1772).

- **A copy of unsaved changes that this version cannot read can be discarded.**
  The application asks whether to keep it or discard it, and deletes it only
  when you choose Discard. Before, it said that the copy was set aside, and you
  had to delete it by hand (#1783).

- Reviews use SCCG 0.15.0. A claim's packet shows the claims beside it, so a
  case that one of them covers is not reported as a gap. Evidence packets show
  which claims the evidence supports and what else supports them, justification
  packets distinguish the sources of support, and challenges include inherited
  context. Saved agent reviews list package availability separately from the
  reasons a reviewer could not judge. (#1788)
- A review packet too large for one answer is no longer sent whole to an agent,
  which might be shown only part of it: the agent is told to read it one pass at
  a time. (#1788)

### Fixed

- **Agents (MCP) turned off asks nothing more.** A request that was on its
  way as you turned it off no longer leaves a question behind (#1737).
- **A pairing that gets no answer says so.** Where another program holds the
  port and says nothing, the browser's dialog tells you after a minute that
  nothing has answered, instead of waiting for ever (#1737).

- **A recovery copy that cannot be read or moved no longer turns recovery
  off.** The status says that it was left where it is, and the changes made
  since are kept as soon as it can be moved (#1748).
- **Save As says when it cannot rewrite the references to other files**
  because the system does not tell what the new folder is. Nothing is
  written then (#1748).
- **Discarding a recovery copy after Save As over another file no longer
  removes that other file's own copy** (#1748).

- **The text size chosen last is the one shown**, also when it is changed to
  and fro quickly in a large case (#1748).

- **Five faults of challenges and findings** (#1753):
  - A challenge is open again when the proposal that answered it is undone and
    opened again.
  - A challenge recorded in the case is not opened again while its counter goal
    is there; before, recording it once more added a second counter goal.
  - A finding its agent withdrew while its Resolve form was open is no longer
    resolved or recorded.
  - A new report never shows the decision made on one that was removed.
  - What is said when a review is opened counts the elements challenged with
    nothing found.

- **Rejecting a proposal while the ones built on it are being checked** no longer
  mixes up their elements: they are checked first, as before an accept (#1754).

- **A reference to a module that holds other modules stands for what that
  module's own interface publishes.** Goals that only the interface of a
  module inside it publishes are no longer counted, so a claim no longer
  seems to reach evidence through a goal the module does not publish (#1755).
- **An away element that cites what a linked file's interface does not
  publish is reported** (AF-GSN-016), as one of the case's own modules is
  (#1755).

- **What a module publishes is no longer mixed with what a module inside it
  publishes.** Where a module or one around it has an interface, a reference to
  the module stands only for the goals one of those publishes. An away element
  that cites from outside, not through an interface, what only an inner module
  publishes is reported and no longer offered: promote the element in the outer
  module first. Ending a promotion names the away elements it leaves so
  (#1755).

- **GSN Metamodel files:** an away goal shows the undeveloped mark, or the
  mark of support by contract, of the goal it cites; a cited line carries no
  assurance claim point and says nothing about what it reaches; and the
  import refuses a context, choice or away context with two names instead of
  keeping one of them (#1756).
- An artifact whose only challenge cannot be drawn is no longer drawn as a
  Solution, but as an element of unknown kind (#1756).

- **An edit no longer closes a circle of support through another module**, by
  an away element or a module reference further down the branch: a move, a
  connection, or an away element or module reference added is refused, and the
  dialogs say which modules and joins would close one (#1757, #1771).
- **Moving an away goal or a module reference that is joined to nothing asks
  whether it is support or context**, as Connect does. The away goal was
  always made support, and the module reference was refused (#1757).
- Removing an element or a line is refused where it would take an assurance
  claim point naming a goal in another file, which the diagram does not show
  (#1757).
- An assurance claim point whose goal rests, through another module, on the
  line it is about is refused, and AF-GSN-035 reports one a file holds (#1757).
- Changing a text's language to one it already has never leaves two texts of
  one language, and removing the last alternative of a choice in a pattern
  keeps the choice and its bound (#1757).

- Removing an element is refused where a relationship the diagram does not
  draw would go with it: it was deleted, and nothing said so (#1757).

- **A linked file that is a named pipe no longer makes the application
  wait for ever** on macOS and Linux. It is refused as a file that cannot be
  read (#1760).

- **Questions of an agent that is gone.** When an agent's session ends, a
  question it left waiting goes away by itself, and a client that starts
  again and again can no longer pile them up (#1761).
- **Not now stays when agents are turned off and on.** A Not now and the
  count of an agent's findings last until the case is closed or opened
  again, as the question says; what you allowed for the case still goes, and Always for
  this client stays until you withdraw it (#1761).

- **Connecting an AI tool shows no key of an address.** Of a server that has an
  address the host is shown and the rest is named, its arguments too, as they
  can hold a key. The arguments of a server that is a program are still shown.
  An entry with an address is never taken for Assurance Forge's own, and its
  arguments are not carried over when it is replaced (#1764).
- **Connect does what you confirmed, or nothing.** It is refused when another
  settings file than the one you were shown is in use by then, or when the
  tool's own bundle or plugin was switched on or off, so that the entry would be
  replaced where you confirmed its removal, or the other way round (#1764).
- **Copies of a tool's settings.** On macOS and Linux you alone can read them.
  Two made at the same moment no longer share a file. One that was not needed,
  or could not be written whole, is deleted, and where it cannot be you are told
  where it is, as it may hold keys (#1764).
- **Claude Code's own command that does not end.** Connect no longer waits for
  it without limit, and says that it may still be running (#1764).

- **Undo after Save As to another folder keeps the links to other files
  working.** It takes back your last edit, as you would expect, and the links
  go on naming the same files from the new folder. Before, it brought back the
  links as they were in the old folder, and the next save wrote them. Undo
  goes no further back than to an earlier version of the case with a link that
  cannot be written from the new folder, for example because its file is gone
  or you saved the case over it (#1765).

- **A finding is kept against a crash at once.** One made while the diagram
  waited for its Japanese font was in no recovery copy until something else
  changed. A copy whose keeping fails is now tried again, and said when that
  fails too, however steadily you work (#1767).
- **Ctrl+S from a field whose text is refused saves nothing**, also in the
  browser with linked files, where the earlier text could be saved and said
  to be saved, and just after a file has opened (#1767).
- **A saved case is not called unsaved** after a change of language whose
  font came late (#1767).

- **Adding another description no longer takes the cursor out of the one
  before**, nor applies it half typed (#1769).
- **A new description you remove at once is not added all the same**, nor is
  one whose text you clear at once (#1769).
- **Mark as another language takes the name you typed last**, also when you
  typed it just after choosing the command (#1769).
- **A text you undo before it is drawn no longer stays in its field.** It
  could with the first Japanese text in the browser (#1769).
- **Element Properties and the Glossary tab stay where you are working** when
  the answer to a removal, an added category or a change of language comes
  after you have gone on to another term or field (#1769).
- **A covered item whose version is not known says so** in place of an empty
  field (#1769).

- **A placeholder in the description of a line is asked for** when a pattern
  is used, and one left unfilled there is a warning, as in a node. A line above
  a list is made once for all its instances, so a placeholder that each
  instance fills differently stays in it, with that warning (#1770).
- **The notes and tags on a pattern's lines are built with them** when it is
  used or instantiated, where they were lost without a word: the record that
  lets a line's defeat be cleared is one. A participant description and a
  constraint stay with the pattern, as a node's do (#1770).
- **A pattern is refused when a line of it holds a text a use cannot build**:
  one that names another element, or a placeholder that would stay in the case
  with no warning to say so. The dialog names the line (#1770).
- **Two identical lines in a list keep their own answers** in Use pattern…
  when one of them is removed (#1770).
- **Use pattern… says so when it could not work out what a pattern asks**,
  where a click could do nothing before (#1770).
- Two patterns that differ only in how their parts are nested, or in the
  glossary term a name is, are no longer taken for the same pattern (#1770).
- **Removing a pattern with several top goals is refused** while a goal of the
  case names one of them. Its links were cleared before (#1770).
- **An alternative that is chosen and then left out no longer counts** towards
  the number a choice asks for, so a pattern asking for two of three is not
  built with one (#1770).

- **Files from other tools keep what they hold.** Adding or linking an
  assurance claim point keeps a claim the line names in another file, and a
  confidence module that holds an element of another file, or content
  Assurance Forge does not read, is no longer deleted with its assurance
  claim point (#1771).
- **Making a module's first element public names the module references whose
  goals it changes**, beside the away elements reported (#1771).
- A context line that takes the place of a wrong support line keeps that
  line's name, and the repair is refused when that would lose or change the
  name of either. A confidence argument's module needs a name no other module
  has. A line with premises in two modules goes with the last of its ends to
  leave. The contract table no longer counts a solution of the contract
  module's own as evidence (#1771).

- **A contract cites the module you chose.** When a module and one around it
  both publish an element, an away element added in a contract module goes
  through the interface of the module it was chosen in, where the first one
  was always taken. An agent names it with `module` (#1771).
- **A contract is read by its own participants.** The contract table names the
  module an element was cited through, a participant named by its module lends
  only what that module's own interface publishes, and a reference to a contract
  does not stand for a goal of the contract's own (#1771).

- **Change impact no longer leaves out a goal above a Strategy** when an away
  goal in the Strategy's context rests on the changed report, or the answer to
  a challenge of the Strategy does. Evidence whose challenge was
  answered is also no longer listed as a repeat of the answer's evidence
  (#1772).
- **The version a report was made for is kept.** Where another report is
  recorded as covering an artifact at its version, giving, changing or
  clearing that version is refused, as it would change what the other report examined (#1772).
- **An input that another tool added something to is no longer deleted** when
  the last report stops covering it (#1772).
- **A text whose glossary term is missing from the file is no longer replaced**
  when another text is moved to its language (#1772).
- **A text shown from `en-GB` or another regional tag is the one edited** when
  an empty text tagged `en` is beside it: clearing it, typing over it and
  moving another text to English no longer leave it hidden (#1772).
- **Evidence whose citation of one file is written twice takes a new
  location** without being asked which file is meant (#1772).
- **A term, category or glossary whose name is a glossary term shows that
  name**, and counter-evidence far down a long chain of challenges is listed
  with its claim (#1772).
- **A document number that only a pattern's copy names is listed** among the
  acronyms the glossary does not define (#1772).

- **Evidence can be given a location, a version or a date after a pattern
  that brings its own evidence package is used.** It was refused when the case
  had no evidence package of its own; one is now made for the case (#1772).

- **A split export says where a counter goal's argument is.** A counter goal
  that challenges two of the diagrams is whole with what it challenges first,
  and repeated in the other with the mark that names the diagram its argument is
  in. Before, it could look undeveloped there, as could a goal it challenges
  (#1773).
- **The website kit keeps what the reader chose** when the page changes an
  attribute of the diagram: the node selected by a link, the place moved to,
  the rows collapsed and the details closed. `view` and `selected` set together
  work in either order (#1773).
- **The website kit leaves the page's own alone**: its titles are never
  headings, and the page's state of its history stays when a node is selected
  (#1773).
- **Pressing a term again closes its definition** in an exported page (#1773).

- **Closing the browser's tab asks about what you are still typing**, in a
  case that is otherwise saved (#1775).
- **The file or pattern asked for last is the one that opens**, when the one
  before it was slow to be read. Use Pattern keeps the goal it was asked on
  (#1775).
- **A preview still waiting for its font holds up nothing in the next file**,
  and the element of a proposal being previewed is brought into view once it
  is drawn (#1775).
- **A finding, or an element marked as looked at, is taken after the edits
  made just before it** (#1775).
- **A text that could not be applied is no longer lost without a question**
  when another file is opened, or the file or window is closed. **Go back**
  returns to its field, with the text and why it was refused. A refused text
  on one line, such as a glossary term's, now also stays in its field (#1775).

- **The changes of a proposal say more exactly what they do.** A later change
  names a node the proposal adds by the line that adds it. A new element's name
  and statement are marked as such. A text with nothing visible in it is no
  longer quoted as an empty line, and a new pattern's name stays on one line.
  Removing the label of a choice says that every language of it goes, and how
  many alternatives must be supported (#1779)

- **What was said of an undone goal is not said of the next one.** When the
  next goal got the internal id of the one undone, as a Strategy's first goal
  does, a proposal or a finding on the undone goal was taken to be on the new
  one. The proposal is now outdated and cannot be accepted, and the finding
  says that its element is no longer in the case (#1782).

- **A copy of unsaved changes that another tab of the browser keeps is not
  lost.** Closing or saving a file removes only the copy this tab wrote or
  restored itself, and a copy of another tab found in its place is set aside
  and offered when the file is next opened. Nothing is kept while a copy is
  still being looked for (#1783, #1748).
- **Copies set aside in the browser before 0.8.0 are offered** as their file
  is opened, those that can be read (#1783).
- **What could not be done with a kept copy is said**: a Discard that failed,
  and a damaged copy that could not be set aside, after which the changes made
  since are kept as soon as it can be (#1783).
- **A decision on a proposal is of the review you were looking at**, not of a
  report opened while its question was open or while it waited, and one made
  twice in haste is sent once (#1783).

- **A double click on Discard discards one copy of unsaved changes, the one
  shown.** When the next copy was asked about at the same place, the second
  click discarded that one too, unseen (#1783).

- **Saving a file that had gone from the disk no longer replaces one that
  another program makes there at the same moment.** You are told that the file
  has changed, as for any other. On a drive formatted as FAT or exFAT, as many
  USB sticks are, a very short moment is left in which it is still replaced
  (#1783).

- **A text typed again is sent, whatever became of the first one.** Typed
  while an earlier, equal text was refused, or after an Undo took it back, it
  could be marked as refused, replaced by another, or left out without a
  word (#1784).
- **Why a text is refused is said also where its field has become read-only**
  meanwhile (#1784).

- Reviews now list direct contexts, assumptions and justifications in argument
  order, so the first ones stay in the packet when a list reaches its limit. (#1788)

- **A case that names other files is not saved through a link to a file in
  another folder.** Save As… onto a symbolic link wrote references that named
  other files, or none, once the file itself was opened. The application now
  says so and writes nothing: choose the file itself (#1795).
- **A copy of changes that could not be deleted is said to be there still**, a
  Discard that failed among them, and the application tries again as you go
  on. Before, changes you had undone or discarded could be offered again
  without a word (#1795, #1783).
- **Undoing, saving or closing deletes only this window's own copy of the
  changes**, never one that another window of the application has written for
  the same file since (#1795).
- **The copy that holds your unsaved review stays until another place holds
  it.** Where the case was saved, its review was not, and the new copy could
  not be written, the application deleted the copy from before the save
  (#1795).

- **What was silent is said** (#1799):
  - Closing the browser's tab right after an edit or a change of the review
    asks first, as it does for other changes not saved.
  - Rejecting a proposal with those built on it says which one was not
    rejected, and why.
  - Accepting a proposal says so when it could not be compared what modules
    share, so away elements may be affected.
  - A pattern the application fails to read says that it could not be read.

- **A decision is on the finding you read** (#1800):
  - A finding its agent changed, or somebody else resolved, while you had it
    open to edit, resolve or record is left as it is; the form says so and
    keeps what you typed.
  - Opening another review closes such a form, which is never sent to the
    other review.
  - Pressing Resolve twice resolves once.
  - Reopening an accepted proposal no longer reopens a finding you resolved
    yourself.
  - A challenge that removes the mark of an element challenged with no doubt
    found says so in its own words, not as a check's mark.

- **A review the browser keeps after Save is not lost to another tab or to a
  save that was refused.** Save Review, Discard and Open Review remove only
  the review they are of, and where the save of the review is refused, the one
  kept before it is there again (#1803).
- **Choosing a proposal waits for every decision on its way**, one on another
  proposal and the accept of a pattern too, so that no decision is refused
  because another proposal is open (#1803).

- **A document's version no longer hides a level the glossary does not
  define.** With a document named "SIL-2.1", "SIL-2" in a statement is listed
  again among the acronyms to define (#1804).
- **A new glossary lists the acronyms to define from the start**, while it is
  still empty (#1804).

- **Importing a GSN Metamodel file says what it cannot carry.** A line that
  holds an assurance claim point or an identifier the import would drop, a
  line to an element the file does not hold, a Strategy's line to an element
  of another file, and a name or description of another tool's are refused,
  each named. A description keeps its id (#1808).
- Moving an element, or making a Strategy the reasoning of its line, is refused
  where the line also names an element of another file, which the edit would
  drop or carry to another line unseen (#1808).

- **What you type in a name or statement you have just marked as another
  language, or moved to one, stays yours.** Typed before the answer came, it
  was applied in the old language, and could replace the name just marked
  (#1811).
- **A text you undo at once is sent when you type it again, and does not come
  back on Escape**, in a further description, a covered version, a location,
  a module's description and a pattern's parameter too (#1812).
- **A description you empty and type in again at once is kept**, and one whose
  emptying you undo is back in the same field (#1812).
- **Mark as another language takes the newest name**, also after the window
  has changed its layout (#1812).
- **A text the application did not answer for stays in its field**,
  marked, with why, and is sent again as you edit it or press Enter
  (#1784, #1812).

- **Agents in the browser.** What an agent filed just before its connection
  closed is shown in the Review tab at once. Agents (MCP) no longer stops
  looking for your agent when a program on its port takes the connection and
  says nothing, nor goes on showing that a server refused the page after
  nothing has answered for a minute (#1815).
- **For this session ends with the session.** What you allowed an agent **For
  this session** ends when Assurance Forge notices that its session has ended,
  and the Agents dialog no longer shows the agent as reading or filing because
  of it. With more than eight sessions at once, or an earlier af-mcp, the end
  can go unnoticed: the permission then stays with that session alone, until
  you open another case or turn off Agents (MCP). A question shows the name
  the asking session gave (#1815).

- **The Agents dialog shows all that an agent may do.** It also says when an
  agent may save, or read the files the case cites, and an agent you allowed
  something is always listed, also before its first listed request (#1815).

- **A change of a proposal has one number everywhere.** In a proposal's
  detail, a new element and the texts set on it are one line, now numbered by
  every change it says, such as "1–3". So "Change 4 can no longer be made" is
  the line with the 4, as in the report. Several nodes added by one change,
  such as a pattern's, are told apart. Removing a text is no longer said as
  setting it where its language, or what it said, is not known (#1816)

- **A challenge is never recorded by a goal of your own.** After more than 100
  edits, a challenge whose counter goal you had undone could be shown as
  recorded in the case, by a goal you had made that got the counter goal's
  internal id (#1817). A proposal built on another can still be accepted when
  that id is one the proposals were to give.

- **Connecting an AI tool shows where each argument ends.** A quotation mark in
  an argument, as in a folder's name, no longer makes one argument look like
  two (#1819).

- **The reviews that two browser tabs keep from Save for one case are both
  there afterwards.** A later Save took the place of the review the other tab
  had kept. When the case is opened again, one question lists them all by the
  time each was saved: open one, or discard any. A review stays in the list
  until it is gone, and a Discard that fails is said there (#1821).
- **The question about a review kept from Save has a Not now button.** It, and
  Escape, close the question and keep every review, and you are asked again
  when the case is next opened. Escape used to open the review (#1821).
- **A kept review that you were not asked about is not removed by the next
  Save**, for example when you restored unsaved changes first (#1821).
- **When the browser does not answer whether it keeps a review, the
  application says so** and looks for it again when the file is next opened,
  instead of saying that it is no longer kept (#1821).
- **Open Review… of another review no longer lets the next save remove the one
  the browser kept before it** (#1821).

- **A review report or an export is never written over the case**, nor over
  a case file it links to, whether you chose that file or the report is saved
  by Save Review, by File ▸ Save or by an agent. Save As… does not replace a
  file that the case links to by an absolute path or a `file:` address
  either. An export made of a case that has changed, or is no longer open, is
  not written (#1823).
- **Save As to another folder handles more references correctly.** The part
  of a reference after "?" is kept. A reference that Assurance Forge cannot
  read as a path, or a cited file that cannot be read, refuses the save and
  is named. A cited file that was read twice, and changed between, is asked
  for again (#1823).
- **Importing a GSN Metamodel file with a reference that Assurance Forge
  cannot read as a path** is refused outside the file's own folder, as with
  any other relative reference, instead of leaving it to name another file.
  Such a file that was dropped, and so has no known folder, cannot be
  imported (#1823).
- **A file that a case links to through a link on disk to another computer** is
  not opened in the desktop application: reading it says that it could not be
  read, and Save As to another folder is refused, says why, and what you can do. A case kept on
  a shared folder still opens the linked files on that share (#1823).
- **A proposal that cites a file with no name from the folder you save to** is
  not checked against the case again, and says why, instead of coming to cite
  another file of that name (#1823).
- **Recovery copies and a review report beside a file, behind a link on disk to
  another computer,** are not used in the desktop application, which says so
  once when the file opens. A link to a folder on the same computer works as
  before (#1823).

- **An assurance claim point no longer changes what a module reference stands
  for.** The goal made for one, in the module or in a module of its own inside
  it, counted as one of the module's top goals, so another module's argument
  came to rest on it without a word. When its last claim point goes and the goal
  stays, or the goal is linked to another, it counts, and a change made by hand
  names the references that then stand for it. A goal made in a module of its own before this
  version counts as it did (#1827).

- **Two windows with the same case open each keep their own copy of your
  unsaved changes.** One wrote over the other's, so the changes of the window
  that stopped first could be lost. What each leaves in a crash is offered,
  one after another, when the case is next opened. While a window is open, its
  copy is not offered in another, nor removed by it; the other says that
  there are changes not saved. The same goes for two tabs of the browser. On a
  drive where that cannot be told, a copy is offered, and one you restore
  stays until you discard it (#1828).

- **A save on Windows is tried again when the file is in use for a moment**,
  as while a virus scanner looks at it, for up to two seconds. A file that
  another program changed meanwhile is not replaced (#1828).

- **Removing an element or a line no longer removes support held in another
  file.** A line with one source in the open file and another in a file it
  links to was deleted whole, and nothing said so; the removal is now refused
  with a reason, as it is for a line that joins something in this file it is
  not drawn to. A confidence argument with such a line, or with a solution
  whose artifact is in another file, is kept when its assurance claim point is
  removed (#1830).

- **A refused removal names the hidden element that refuses it.** Where a line
  refers to a Strategy the diagram does not show there, removing the element
  or the line says which Strategy it is and which line refers to it, and so
  does the menu for an ACP and its argument. An agent whose proposal is
  refused for it is told the same. Where the Strategy is also what the line
  starts from, the removal was made and the reference lost; it is now refused
  too (#1830).

### Security

- **A safety case no longer leads Assurance Forge to another computer** through
  a link or a disguised path.
  Looking up a file on another computer can make Windows offer it your sign-in.
  In af-mcp, some ways of writing a path in a case got past its check when an
  agent read a cited file. The desktop application followed a link on disk to
  another computer where a case's recovery copies, its review report or the
  files it names are looked for, in the folders of the pattern library, and at
  the recent files. Both now check where each link in such a path leads before
  they follow it. A network drive you have connected is still used as a drive
  of this computer. Update both, and restart your agent's application (GHSA-8pc4-5vmj-c8c6).

## [0.8.0] - 2026-12-26

### Added

- **F8 swaps between a case's two languages.** The diagram, the Argument
  Navigator and every panel change together, from wherever you are, also
  while typing: what you have typed is applied, and you go on in the same
  text in the other language. The language switch in the panels now changes
  the diagram too, and the diagram no longer follows the language of the
  menus once a case is open. An export of the diagram is in the language
  shown (#1690).

### Changed

- **The braking example says what it does not show.** The backup is now also
  timed when the pedal switch brings it on, in a test table of its own, and
  the assumption that it works says that what its check at start finds is not
  yet shown (#1671).

### Fixed

- **Cancel stops an open while its diagram is being laid out**, on the desktop
  too. It waited until the layout had ended, which can take long for a very
  large case (#1681).

- **A case of some thousand goals, each under the one before, opens.** It left
  the window blank. The Argument Navigator nests 1,000 levels, and lists what is
  deeper at the last of them, each with its level (#1681).

- **The Legend explains the architecture view.** With the diagram of modules
  open, it lists what is drawn: modules, contract modules, interface
  connectors, and each arrow between them, the double arrow among them. It
  was empty there. The exported page and the website kit list them too, and
  an element or a line that is not drawn as GSN has its entry (#1683).

- **A line of the architecture view says what it is.** Select a line between
  two modules, and Element Properties names both, says what runs each way
  (supported by, in context of, or both) and which interfaces it goes
  through. It said "Nothing is selected." (#1684).

- **The Overview and Diagram switch can be read in a narrow window.** The
  controls over the diagram go onto a second row where they do not fit, instead
  of cutting the switch to a sliver (#1703).

- **A valid case file with a tab or a line break after `<?xml` opens.** It was
  refused as malformed (#1714).

- **For this session lets in one session of an agent.** When a second session
  of the same agent asked while the question waited, your answer let it in
  too. Each session now has its own question, which says how many are asking
  (#1735).

- **An agent lists the cases and patterns of a large folder in much less
  time.** For a folder with 35,000 files and folders in it, on Windows, it
  took two to three seconds and now takes less than half of one (#1736).

- **An edit in Japanese is no longer lost without a question while its fonts
  load.** In the browser, such an edit in an English interface is marked as not
  saved at once, and kept to recover about a second later, also when the fonts
  cannot be loaded; and Close, Open, a recent file, a dropped file and an import
  ask about it (#1744).
- **Three more changes are asked about before they are lost:** a text still
  being typed when a file is dropped or the desktop window is closed; a change
  made while the next file, the example or a pattern is still being read; and a
  finding, yours or an agent's, filed while the question is open (#1744).
- **A change asked for while a proposal is being closed no longer reaches the
  case, nor the other way round.** It is refused, and can be made again on what
  is then shown (#1744).

- **A case saved to another folder can be saved again.** After Save As… of a
  case that cites other files, Save was refused until the case was edited
  again, saying that the case had changed (#1745).

- **A review report changed by another program is no longer overwritten.** In
  the desktop application, when the report has changed on disk since it was
  opened or saved, Save, Save Review, an agent's save and a save on accept
  leave it as it is and say so; Save and a save on accept still save the case.
  Use **Review ▸ Save Review As…** for another name, or to replace it. A case
  file or a report that is there but cannot be read, and so may have changed,
  is not overwritten either (#1746).

- **The browser no longer loses unsaved changes when its storage fails for a
  moment.** When the copy kept against a crash could not be read as its file
  was opened, the browser took it for no copy and deleted it. It is now read
  again, and while it cannot be read it is kept, the status line says so, and
  it is offered when the file is next opened. A copy set aside that is
  damaged is said once, and kept; one of a later version is said at each
  opening, and offered by a version that can read it (#1747).

- **A proposal built on one you remove no longer changes another element.**
  Checked against the case again, it could name another goal of yours in
  place of the one that was never made, and accepting it wrote over that
  goal. It now stays one that cannot be accepted, and says that the proposal
  it was built on is gone. The same holds where you took back, in the
  proposal it was built on, the change that made the goal and have made no
  other there since (#1749).

- **A proposal checked again no longer changes another description than it
  meant.** One that changes or removes a further description of an element
  names it by its number. After you removed an earlier one, **Check against
  the case now** let it change the next one instead. It is now refused, and
  so is one where the description it meant is no longer known. The Review tab
  also says the text that the change replaces or removes (#1750).

- **Your edit of a line's description is no longer written over by a
  proposal.** An agent's proposal that both added a goal under a strategy and
  described its line stayed ready to accept after you edited that
  description, and accepting it replaced your text. It is now out of date
  after your edit, until you check it against the case (#1751).

- **The identifiers of a waiting proposal's goals no longer change places.**
  When you accepted two other proposals first, the Review tab, and the agent
  that made the waiting one, could be told each of its goals' new identifier
  as another's (#1752).

- **Accepting or rejecting a proposal no longer reaches another case.** When
  another case was opened while the proposal was still being closed, the
  accept or the rejection could reach that case's proposal of the same name,
  as each case begins at P1. It now stops; when the open dialog is cancelled
  or a recent file is no longer there, the case stays open and it goes on
  (#1775).

- **A proposal's changes list the statement of a new element in every
  language.** Where a proposal added an element and wrote its statement in
  two languages, the Review tab quoted only the last of them, so you could
  accept a text the list never showed. Each is now quoted, and one
  written after a text is moved to another language or removed is listed on
  its own. A line break in a quoted text no longer joins the words around it
  (#1776).

- **Move to German no longer writes the text back in English.** A description
  typed in one language and then moved to the other from its menu, also in
  place of the text there, was at once written again in the first, as a second
  edit, with nothing said: the case then held the same sentence in both. It is
  now one edit, and the first language is left empty. The same for any second
  language, in the case and in a proposal. If you moved a text you had just
  typed, look at both languages of that description (#1778).

### Security

- **A small case file made to be slow no longer keeps the application busy for
  minutes.** A file of a few goals that each support all the others, with one
  very long word, with very many assurance claim points, or with one long text
  of addresses beside many goals, kept the diagram or the problem list busy for
  minutes or more, or took gigabytes of memory.
  The work of drawing a diagram now has a limit, which otherwise only a case
  with very many crossing lines can reach; past it, lines are drawn straight,
  claim points where they first fall, and web addresses and terms without
  their links (GHSA-6pgw-4gq8-798m, #1681).

- **A case that cites very many other files, and a GSN Metamodel file with
  very many public elements, no longer keep the application busy.** The first
  did at each change of the case, for ten seconds in a file of 14 MB, and the
  second when it was imported, for 18 seconds in one of 0.4 MB (GHSA-6pgw-4gq8-798m).

- **An identifier that ends in the largest number the application holds no
  longer stops it.** After `G18446744073709551615`, in a file opened or in an
  agent's proposal not yet accepted, the next element added, or the list of
  problems of a file where two share it, left the application refusing every
  action until it was started again. The next element is given the lowest
  number free (GHSA-cg74-rv8p-pwgj).

- **A pattern file made to be slow no longer keeps the application busy for
  minutes.** A pattern with very many different tokens or parameters did when
  it was opened, and when the Patterns panel listed it without its being
  opened; so did, for less long, a glossary of very many terms that each start
  the next. A term of more than 1,000 characters is kept as it is, but its uses
  in statements are no longer marked or listed (GHSA-6pgw-4gq8-798m).

- **A review report numbered to the largest number can no longer spoil a
  review.** Opened, it made the application give two findings, proposals or
  requests one id, after which the review could not be saved, or a review
  request not be cancelled. Such a report is refused, as a malformed one is.
  A recovery copy kept of such a review still gives back the case's changes;
  the review it brings back cannot be saved as a report while it holds such an
  id (GHSA-xfcc-2xjx-6hc9).

- **On Windows, the desktop's page can no longer send data out over WebRTC.**
  WebRTC is what browsers make calls with. A script that got into the page,
  which no known way lets it, could have sent data to another computer with
  it. A proxy set in Windows is no longer used by the window either, which
  needs no network. The settings of the window are carried over (#1722).

- **af-mcp reads no file a browser page names.** A page in a browser cannot
  have an agent read a file on your computer. af-mcp now holds to that by
  itself, where it relied on the page to refuse (#1739).

- **The desktop opens only the links What's New really has.** It opened any
  address of the project on GitHub that looked like one of them. A script that
  got into the page, which no known way lets it, could have spelt words of your
  case in such an address. What such a script could still do is in the threat
  model, NB5 (#1741).

- **A failed setup of Claude Code no longer shows a server's keys on a command
  line.** The older Assurance Forge server was put back with a command that
  held all of its settings, where other programs on the computer could read
  them for a moment. Its environment variables, headers, address and any other
  settings are now never put there: a server that has some is not put back by
  itself, and you are told which file its settings are in. A server that
  another program is seen to have set up meanwhile is left as it is; one set up
  in the moment before Claude Code's own command runs can still be taken out,
  as that command cannot be told which server to expect. A server's program and
  arguments are still put there, as they are whenever Claude Code starts it, so
  do not give a key as an argument (#1742).

## [0.7.0] - 2026-12-25

### Upgrading

- **Reviews from 0.6.0 open as they are.** The other way, 0.6.0 does not open
  a review file, or a recovery copy, in which guidelines are assessed one by
  one (#1397).

### Added

- **A first case, step by step.** The user guide has a new page, "Your first
  case", with pictures: a claim, its argument, evidence and a gap left on
  purpose, in about ten minutes. The installation guide names each file of a
  release, and says how to set up Codex, Gemini CLI and Cursor (#1278).

- **View ▸ Panel Sizes…** makes each open panel smaller or larger with
  clicks, without dragging its edge (#1295).

- **An element can be public in the modules around its own.** Where a module
  is inside other modules, Element Properties has Public in, with a checkbox
  for each of them. Checking an outer module publishes the element in every
  module between, and a goal's context with it. An agent can propose the same
  (#1361).

- **A guideline that could not be judged is said so.** Your agent now records
  how it assessed each SCCG guideline. One it could not judge is listed under
  its review step in Element Properties, with the data that was missing, and
  counted in the Overview, the Review tab and the exported review. It is never
  shown as nothing found (#1397).
- An assurance claim point's description can be reviewed against the Safety
  Case Core Guidelines, by a person in Element Properties and by an agent, as
  the reasons for confidence in the line it is on. A review of the whole case
  or of a branch takes it too, and a proposal that changes one is marked on
  the diagram (#1397, #1595).

- **Evidence can say who is responsible for a document and whether it is
  approved.** Element Properties has an owner and a status for what a Solution
  cites, beside its version and date. A status can be any words, with Draft,
  In review, Approved and Released suggested. A guideline check no longer says
  evidence lacks an owner when it has one, and an agent can read and propose
  both (#1416).

- **Help ▸ Keyboard Shortcuts…** lists every key of the diagram, the
  application's shortcuts and the keys that apply or cancel a text (#1453).

- **The web application says when a new version is available.** If it was
  updated while your page was open, the status bar says so. **Reload page**
  brings the new version, and asks first about changes you have not saved. The
  page never reloads by itself. When the example, an export, the Japanese fonts
  or the list of licences cannot be loaded for this reason, the message now
  says so (#1568).

- **What's new, in the application.** Press the version at the end of the menu
  bar, or choose Help ▸ What's New…, to read what each release changed. The
  newest is open, and each change links to its issue on GitHub. It shows
  without a connection too (#1577).

- An open finding on an assurance claim point's description has a warning mark
  beside its square on the diagram, as a node's has at its corner (#1595).

- **A glossary can be renamed, and a case can have more than one.** Select a
  glossary in the Glossary tab to change its name or add another beside it,
  or use New Glossary… and Rename Glossary… in the Case Explorer's menu.
  When a case has several, Add term shows which one the term goes in. An
  agent can propose both (#1602).

- **Describe a line.** Select a line, and write what it says in
  **Description**, under **SACM relationship** in Element Properties, in
  English and the case's second language. The description is kept in the file
  and is not drawn on the diagram (#1603).

- **The desktop application connects your AI tools for you.** Review ▸ Agents…
  lists Claude Desktop, Claude Code and Codex, says how each is set up, and
  has Connect, Replace and Disconnect in place of text to copy. You see what
  changes first, and the settings are copied before they are changed (#1619).

- **Assurance Forge Connect, for people who use the web application.** A small
  program that connects Claude Desktop, Claude Code and Codex to Assurance
  Forge, with no text to copy. Get it from Review ▸ Agents… in the browser;
  installing a newer one updates every tool (#1621).

- **A strategy can be marked undeveloped**, as a goal can: in Element
  Properties, from its menu, or by an agent. Adding a goal under it clears
  the mark. SACM 2.3 has no place for it, so it is saved as Assurance Forge's
  own label, which other tools keep but do not understand. A GSN Metamodel
  file with such a strategy can now be imported (#1636).

- **Go through proposals one after another.** In the Review tab, **Accept and
  open next** accepts the proposal shown and opens the next one you can decide
  on, with no question in between. Ctrl+Enter (⌘Enter on macOS) does the same.
  A proposal built on another waits until that one is decided, and its detail
  now links to it (#1648).

- **Reject and open next.** Rejects the proposal shown and opens the next one
  you can decide on. **Reject…**, which lets you say why, is then under
  **More** (#1649).

- **Accept a proposal together with the ones it needs.** A proposal built on
  another offers **Accept P17 and P24…**, which lists what each changes and
  accepts them as one step you can undo (#1649).

- **Reopen a proposal.** A proposal you rejected can be opened again, and so can
  one you accepted and then undid. Undo straight after **Reject and open next**
  does it too (#1655).

### Changed

- **Instantiate… and Use pattern… take assurance claim points.** A pattern
  whose lines carry an ACP is no longer refused: each instance of the line
  gets an ACP of its own with a copy of its confidence argument, one in a
  module of its own in a new module. A branch with a context on one of its
  lines is still refused (#962).

- **The keyboard's way to an element's menu is easier to find.** A row of the
  Argument Navigator opens its element's menu, with a right-click, Shift+F10
  or the menu key. While an element is being moved, a (?) says how to choose
  its new place with the keyboard (#1299).

- **Connect recognises the Codex plugin.** When Codex already has the
  Assurance Forge plugin, View ▸ Agents (MCP) and Assurance Forge Connect say
  that the plugin connects it, and add no second server. (#1321)

- **When the web application cannot start, it says why.** The page says what
  went wrong, what to do about it, and a code you can look up in
  [the user guide](docs/user-guide/did-not-start.md). **Copy details** gives
  your IT support or us what is needed to find the cause. Nothing is sent
  (#1382).

- **Clearer marks on a selected node.** A selected choice, GSN's solid
  diamond, now has a thin line just outside it, as light as the marks of the
  other selected nodes, in place of a heavier ring. A problem mark on a
  selected or focused node keeps a little ground round it, so the lines of
  the selection no longer run into it (#1425).

- **One switch chooses the language in Element Properties.** In a case with
  two languages, **EN | JA** (or your second language) at the top of the panel
  chooses the language of every text below it, instead of two fields for each
  text. A text written only in the other language is shown under the empty
  field, so you can see it is missing. A name written in the other language
  can be replaced or marked as the language it is in (#1454).

- **Guidelines are easier to choose from.** In New finding…, the list of
  guidelines keeps its height while you search and says so when nothing
  matches. The one chosen is brought into sight. A press anywhere on a choice chooses it, here, in the Agents dialog
  and where a challenge is resolved (#1460).

- **In the browser, Agents (MCP) says when your agent's af-mcp is another
  version** than the page can pair with, instead of waiting without a word. The
  download of af-mcp is now a link, so its address can be copied and
  "Save link as…" works (#1465).

- **The Glossary and Pattern Properties have Element Properties' EN | JA
  switch.** In a case with two languages, each text is one field in the
  language the switch is on, and the switch moves in all three places
  together. A category added while it is on JA is named in Japanese. (#1570)

- **A pattern's choice and multiplicity label are where you look for them.**
  In a pattern, **Add choice** is in a Goal's menu beside Add Goal, and says
  that it needs two Goals or more below it until they are there (#1576). After
  you give a line a solid ball, **Multiplicity label** ("n", "0..x") is in
  Element Properties of the line, as well as of the element below it. A press
  on the label in the diagram selects its line (#1579).

- **The example has a glossary.** Help ▸ Open the example now shows terms such
  as safety goal, ASIL and FMEA, defined in English and Japanese and marked
  where the texts use them (#1584).

- **Adding a term asks for the term and its definition.** Its details have an
  optional full name, for an abbreviation such as ASIL, and the list shows each
  term as the texts write it (#1586).

- On Windows, uninstalling Assurance Forge also disconnects the AI tools it had
  connected, and installing a newer version no longer needs those tools closed
  first (#1621).

- **Proposals are listed in the order you can accept them.** Under the
  **Proposals** filter, a proposal built on another is indented under it
  (#1649).

- **The Glossary tab shows terms under their categories.** One tree replaces
  the Terms and Categories views, and Add term and Add category are both
  always there. A term added with a category selected goes in it,
  in one undo step, and an agent can propose one so (#1657).

### Fixed

- A text that could not be applied, and that the element later gets all the
  same (by Redo, or by accepting a proposal), is no longer marked as refused
  (#1394).

- **An agent is told the right step to correct.** When a proposal tags the
  case's texts with one language and then another, the refusal now names the
  second tag and says why, not a later step (#1421).

- The braking example's Overview is seen whole in a window 1280 px wide, such as
  a projector's, with the panels open. Its first diagram was cut at both sides
  (#1488).

- In a narrow window, the Problems panel shows each problem's code under its
  words instead of beside them, so the words are no longer squeezed into a
  thin column (#1561).

- **Keyboard focus is kept when a file does not open.** The welcome page comes
  back with the focus on what was chosen: the example, Open or the recent file
  (#1571).

- **A document's number is no longer taken for an abbreviation.** In a case
  with a glossary, the problem list asked for a definition of numbers such as
  FIT-07, also when the case has a document with that number in its name
  (#1584).

- **Glossary terms are underlined in the module view too**, in the
  application and in the exports, with the definition on hover (#1586).

- **A glossary term is easier to tap.** On a touch screen, a finger beside an
  underlined term opens it too (#1587).

- In the Overview's pictures, the rings that mark incomplete elements are no
  longer cut off at the lower edge (#1595).

- **A term's categories are read in their own language.** A screen reader now
  reads each category's name in the Glossary in the language it is written in.
  (#1609)

- **Pattern Properties shows more of the Name and Identifier.** Their fields
  take the panel's whole width, so ordinary ones are no longer cut off.
  (#1610, #1612)

- **A module that shows another module's goal can get its own.** Right-click
  its empty canvas and choose **Add Goal**; it was missing while the module
  had no goal but drew another module's. (#1624)

- **A line removed in a contract module can be drawn again.** Connect to
  Parent… on an away element that stands alone there joins it under an away
  goal, in support or as context, so it need not be removed and added
  again (#1629).

- **The import dialog's links stand in line.** In the table of what cannot be
  imported from a GSN Metamodel file, an element's link sat a little below
  the reason and the code of its row (#1638).

- **A module's public elements have a readable row in the Case Explorer.** The
  row under a module that says what it makes public showed an internal id such
  as `argument_package_2_interface`. It now says **Public elements**, unless the
  file gives it a name (#1643).

- **A proposal checked again no longer writes into another proposal's
  element.** It could happen to a proposal marked as out of date, built on one
  whose new elements had since been given other ids (#1651).

- **Check against the case now** no longer lets a proposal write into another
  proposal's element after the one it was built on was removed (#1658).

## [0.6.0] - 2026-12-23

### Upgrading

- **Cases and reviews from 0.4.0-alpha.1 on open as they are.** The other way,
  0.5.0 does not open a review file that holds a decision, or an agent's
  suggestion of one, on a report a change affects (AF-REPORT-004), and does
  not offer a recovery copy this release wrote. Use 0.6.0 for such a review
  (#1489, #1504).

### Added

- **An Overview of the whole case.** Choose Overview beside the zoom controls,
  or in View, to see what is left to do: what is to be resolved, what is not
  finished, and how much has been reviewed with the Safety Case Core
  Guidelines (SCCG). A goal marked undeveloped is listed apart from one that
  simply has no support. Small cases are shown as a picture of each module,
  filled in as elements are reviewed; large ones as a table of modules that
  open into their claims. Choosing an element shows it in the diagram, and
  Ask an agent to review… starts from the first claim never reviewed (#1488).
- **What each report covers.** Element Properties shows, under a cited report's
  version and date, what the report examined: components, requirements or
  conditions, each at a version. Add covered item… chooses one the case has
  already or names a new one, and Stop covering takes one away. It is kept in
  the SACM file. The braking example says what its reports cover (#1489).
- **What a change affects.** Review ▸ Open Change File… reads the versions the
  product's parts are now at, and the Overview shows which reports examined
  another version, the goals that rest on them, what is not known, and what
  rests on that. It calls nothing wrong, and does not change the case (#1489).
- **Decide on each report a change affects.** Still valid, with a reason, or
  needs an update, of the evidence or of the claim it supports: kept in the
  review file with who and when, and asked again when the change is to another
  version (#1489).
- **An agent can look into what a change affects.** It reads the change, reads
  each report, and suggests a decision with its reason. The Overview shows the
  suggestion, for you to accept or dismiss; until you do, nothing is decided
  (#1489).
- **A demonstration to follow.** The project's repository has a folder,
  `testdata/demo/braking`, with the braking example and the nine documents it
  cites, to read or to give to an agent, and a guide, "When the product
  changes". The example also says that track test TT-12
  covers the brake control unit, so a new unit asks for it to be looked at
  again (#1489).

### Changed

- **What the pointer is over is marked sooner.** The diagram now draws it in the
  frame the pointer moved in, one frame earlier than before, on small and large
  cases alike (#701).

- **Setting up an agent in the browser starts with the file it needs.** The
  Agents dialog has three steps: set up your agent, pair it, and the agents
  that have called. The first downloads Claude Desktop's bundle, or af-mcp for
  another client, for your system. When nothing has answered for a minute, the
  dialog says so and what to check, such as an older Assurance Forge server
  in the agent (#1465).

- **A second language is added from the File menu.** **File ▸ Add a second
  language…** replaces the Add a language… button under every element's
  description. Once the case has a second language, the item is **Second
  language…**, to see or change it. The status bar confirms the choice when no
  element is selected (#1482).

- **A more realistic example.** The example on the welcome page and in **Help**
  is now a small safety case for a car's braking function. It argues each hazard
  against a measurable safety goal, and explains in modules of their own how the
  hazard analysis and the FMEA were done. One doubt is answered, and one goal is
  left open, as in a real case under way (#1484).

- The welcome page says what Assurance Forge is for: building, reviewing and
  challenging an assurance case, with your own AI agent and the Safety Case
  Core Guidelines. **Explore an example** and **Connect an AI agent…** lead
  when you have no recent files; when you have some, they come first. **Help ▸
  Open the example** is now **Help ▸ Explore an example**.

### Removed

- Review reports are always written as version 13 and recovery copies as version 18, not in the lowest version that could hold them. An earlier release does not offer a recovery copy this one wrote. A review report of versions 1 to 3, from test builds of the start of December 2026, is no longer read (AF-REPORT-002).

### Fixed

- **The standard's clause for a problem is shown above the list.** Choose the
  problem, then the (?). It was a button inside the row, which screen readers
  could not announce properly (#1398).

- **The ⋯ menu of a description says what it is.** It was named after the
  text's language; it is now "Actions for Description, English" (#1401).

- **The fields in Element Properties stay in place.** They moved sideways when
  you went from an element to the open module (#1408).

- **A resource that another file may cite is no longer offered for removal.** In a
  case split over several files, the Problems panel said that nothing cited such
  a resource, and removing it could break the other file (#1409).

- **A language used only in an evidence location counts as the case's second
  language.** A third language could be added to such a case (#1438).

- **An agent can write in a language its own earlier proposal adds.** A proposal
  built on one that tags the case's texts with a new language was refused when
  it wrote in that language (#1439).

- **Help ▸ Open the example asks before it replaces your case.** It opened the
  example at once, and changes not saved were lost. It now asks whether to
  save them, as File ▸ Open does (#1480).

- **The Review panel's Checked count can be completed.** It counted away
  elements, which are reviewed in their own module, so a case with one never
  reached its total (#1490).

- An accept of a chain of proposals that is refused leaves the open proposal open. It was closed when it held no change yet, when it was edited after another was built on it, or when the chain together changed nothing.

- **An agent's review is announced once per element, not once per check.** The
  status line says each finding as it is filed, and an element once when its
  last check finds nothing (#1506).

- The Claude Desktop bundle and the Claude Code plugin carry the licence text
  of every package af-mcp is built of, and a release has the same texts beside
  af-mcp alone.

- A case that holds something that is not valid SACM, such as another tool's own attribute or a reference to nothing, can be saved again: it is written back as it was, and Problems still names it. Every save, and the recovery copy, was refused as a fault in Assurance Forge.
- A line that holds another tool's content is not replaced by a move, a repaired join or a folded Strategy, which would have dropped that content.

- A finding or a proposal that names a removed element no longer moves to a new one once the case is opened again: the new element is not given the old one's id.

- Suggestions an agent made for another change file, or before the case was
  edited, are listed in the Overview, where you can read and dismiss them.
  Before, they were kept in the review and shown nowhere (#1551).

- What you are typing in stays where it is on the screen when an agent's
  suggestion arrives above it in the Overview (#1552).

## [0.5.0] - 2026-12-22

### Added

- **An away element's own text can be cleared.** When a file gives an away
  element an identifier, name or statement of its own that differs from the
  element it cites (AF-GSN-015), the Problems panel offers to clear it, in
  one undo step, so only the cited element's text remains; the diagram, which
  already drew the cited text, does not change. An agent can propose the same
  (`clearAwayText`) (#742).

- **How accessible the interface is.** The website has a first assessment
  of the interface against WCAG 2.2 Level AA, criterion by criterion, with
  what was checked, what was not, and an issue for each gap found (#1019).

- **A quick start, and a guide to installing and securing Assurance Forge.**
  The website has a quick start, from download to an agent's first review,
  and a guide for whoever installs the application or decides whether it
  may be used: how to check a package's checksum and where it was built,
  what the application keeps on your computer and in your browser and
  where, how to let an agent reach your cases and no further, what leaves
  your computer, and how to remove everything it keeps (#1278).

- **Lines by keyboard.** With a node active on the canvas, Alt+↑ (⌥↑ on
  macOS) selects the line that joins it to the node above, and Alt+↓ goes
  back; the node's menu offers the same as Select Line. The line is drawn
  with a focus ring, a screen reader is told its kind and the nodes it
  joins, and Delete, Shift+F10 and the context-menu key act on it as on a
  line clicked. Removing a selected line selects the node it joined. Every
  line on the diagram can be reached so: the Argument Navigator now also
  lists a node again under the other end of each challenge or neutral line
  that does not place it, as it did for a second parent (#1291).

- **The diagram by keyboard and screen reader.** With the canvas focused,
  the arrow keys move from node to node in the order the Argument Navigator
  lists them: ↓ and ↑ to the next and previous, → to the first node under
  it, ← to the node it is under, Home and End to the first and last, and
  typing goes to the node whose name or ID begins with what was typed. The
  node selected follows, the view keeps it in sight, and it is drawn with a
  focus ring. Enter goes to its first field in Element Properties. Holding
  an arrow key moves at once, and Element Properties shows the node once the
  key is let go. A screen reader is told each node as the Navigator names
  its row: its text, kind and ID, its marks, its line to its parent and its
  problems. Delete on a node listed again under a second parent removes the
  node (#1293).

- **Change a description's language.** In Element Properties, the "⋯"
  menu at the end of each description field's label moves its text to the
  other language: **Move to German** where that holds none, else **Swap
  with the German text** or **Move to German, replacing its text**, which a
  popup says with Undo. A text in another language, or in none, is made the
  English or the German text from its own menu, and each menu removes its
  own text. Each is one undo step, and the status line says when the
  diagram then shows the statement in another language. An agent can
  propose the same (`setStatementLanguage`, `removeStatementText`) (#1307).

- **A legend of GSN's symbols.** A Legend panel, off at first, lists the
  symbols and arrows the diagram draws, or all of them, each drawn as the
  diagram draws it with its name and what it means: elements,
  relationships, decorators, modules, and confidence and challenge. Turn it
  on from View ▸ Panels or with the Legend button beside Fit; it opens as a
  tab beside Element Properties. An exported interactive diagram and the
  website kit have a Legend button beside Glossary that shows the symbols
  their diagrams draw (#1320).

- **Codex, Cursor and Gemini CLI in the agent setup, and VS Code and Cursor
  in one click.** View ▸ Agents (MCP) gives the setup for Codex, Cursor
  and Gemini CLI beside Claude Code, Claude Desktop and VS Code. For VS
  Code and Cursor, Install opens the client, which asks you before it adds
  af-mcp; the link carries only af-mcp's path and its name (#1321).
- **af-mcp on each release.** A release offers af-mcp for each system and
  processor on its own, with the Claude Desktop bundle and the Claude Code
  plugin as a zip, each in SHA256SUMS and with its SBOM, so a client can
  be set up without the desktop application. In the web application, Get
  af-mcp beside the agent setup's (?) leads to them (#1321).

- **Choose a case's second language.** **Edit ▸ Second language…**, and
  **Add a language…** under the first text in Element Properties, choose the
  language the case is written in besides English: German, French, Japanese,
  one of ten others or a language tag. Element Properties then has a field
  for it, which takes the focus. Nothing is stored in the file until a text
  is written in the language; until then **None (English only)** or Undo
  takes it back. The choice holds while the case is open, even if the
  interface language changes, and an agent working on the case may write in
  it too. A case whose texts are written in another second language keeps
  it, and says how many texts hold it (#1322).

- **Connect an element that is already there.** Connect Child… on a goal or
  strategy marks the elements that can go under it, and a click draws the
  line: Supported by for a goal or solution, In context of for a context,
  assumption or justification. Connect to Parent… does the same for an
  element joined to nothing. In the whole case, choosing an element of
  another module adds an away element for it in the parent's module, or
  reuses one there that is joined to nothing. For an away goal or a module
  reference, which can be either, you are asked which line each time.
  Choose from list… does all of this from the keyboard (#1324).
- **An away element joined to nothing is a warning.** Removing the last line
  to an away element leaves it in place, and Problems says so (AF-GSN-036),
  with a repair that removes it (#1324).

- **Claims and evidence is a register to assess from.** Each row is a claim
  with all of its evidence, one line per piece, marked for or against it,
  with the Strategy it comes through, where it is cited from and the support
  it challenges; and the argument the case gives for it, its Justifications
  and its assurance claim points, with the count for and against. In a case
  with modules a row names its module, and choosing it shows the claim in
  that module, never the whole case. Each piece, Justification and ACP in a
  row selects what it names. **Export as CSV…** in the tab's bar writes the
  register as the tab shows it, a line per claim and piece of evidence with
  each element's SACM id and the evidence's location, for an assessment of
  claims supported by evidence (AVSC-D-04-2025) kept in a spreadsheet
  (#1330).

- **The description of a module, a contract module and the case.** With
  nothing selected, Element Properties shows the module, contract module or
  case whose diagram is open: its kind, its name with Rename…, and its
  description in English and the case's second language, written as a
  node's statement is and taken back by one undo. A module's and a contract
  module's description is drawn on its symbol in the architecture view; the
  case's is drawn nowhere. An agent proposes the same change as
  `setPackageDescription` (#1358).

- **Move to Module… on a node.** A node in the wrong module is moved into
  another from its menu, with what is drawn under it only through it; its
  line to the parent then joins the two modules. The dialog lists the
  case's modules, and one that cannot take the node says why: a public
  node, one an away element there cites, or an identifier the module
  already has. One undo step takes it back (#1359).

- **An artifact's name in Element Properties.** A Solution's evidence has an
  Artifact name field beside its version and date. Typing a name records the
  artifact the Solution cites, holding that name alone, in the language you
  choose; what the Solution cites then reads *Artifact "Independent
  Assessment 13"*. Clearing the name keeps the artifact. An agent can name
  one too (#1362).

- **A node's further descriptions, shown and edited.** SACM lets a node
  hold more than one description, and the diagram draws only the first.
  Element Properties now shows the others under the statement, as
  Description 2, 3 and on, in English and the case's second language, and
  adds, edits and removes them, each one undo step; an agent can propose
  the same. A node with two or more descriptions is still reported in
  Problems as a warning, since SACM 2.3's text allows one (#1364).

- **Cite evidence the case already holds.** A Solution can now cite a
  report another Solution cites, or one nothing cites any more, instead of
  typing it again: **Cite existing evidence…** at the end of its Evidence
  section, on its menu in the diagram and on its row in the Evidence
  register lists every artifact and resource of the file, with who cites
  each. An edit of shared evidence changes it for every Solution citing it,
  and each one named under "Shared with" is a link to it (#1380).
- **An artifact nothing in the file cites is a problem you can repair.**
  Removing a Solution never removes the report it cited, which another
  Solution may cite too. An artifact nothing in the file cites any more is
  listed in Problems, with **Remove the artifact**, as a resource nothing
  cites already was; the status says that another file citing it by
  reference would then name nothing. It is refused while anything in the
  file still refers to it. An artifact that takes part in how modules
  link, such as a citation or one an interface publishes, is not listed.
  A case linked with other files, which may cite its artifacts, lists none, nor does one holding a reference into itself
  that cannot be followed, which may cite them; such a reference keeps a
  resource from being listed too (#1380).
- **Stop citing evidence without deleting it.** At the end of the first
  field's label row of each artifact or resource a Solution cites, in its
  Evidence section, **Stop citing** ends
  that Solution's citation of it alone: the report stays in the file, and
  every other Solution citing it still does. The status says who still
  cites it, or that no Solution does, when it is then listed in Problems to
  remove. Undo restores the citation (#1380).

- **The Problems panel finds evidence that restates its work product.**
  SCCG 0.12.0's new pre-check for EV.10 lists, as information, a piece of
  evidence whose text holds two of three signs of restated detail: two or
  more requirement identifiers, a file path, and four or more numbers. Its
  review packet now reports the check, where it said "Not run" (#1397).

- **An Element menu in the menu bar.** It lists what the selected element's
  context menu lists, so every command on a node or a line is found without
  a right-click; with nothing selected it offers Use pattern… and New
  Module…, as the empty canvas's menu now does once the module has its top
  goal. F10 takes the keyboard to the menu bar. A **Review menu**
  holds what is about the review: asking an agent about the element selected, New
  finding…, the review's files, your name for reviews and **Agents…** (once
  Agents (MCP)…, in View). Second language… moves to File, and Use pattern…
  is found in Element. In Japanese, each menu and item is reached by its
  English letter, shown after its name, as ファイル(F) (#1453).

- **An agents button on the menu bar.** It is always in view, says whether
  agents are on ("Agents: on", "Agents: off"), names the agent at work
  ("Agent: Claude Code"), and in the browser says the pairing's state; it
  opens the Agents dialog. It replaces the status bar's agent item, which
  showed only an agent at work (#1464).

- **A Help menu.** It opens the example, and **About Assurance Forge…** shows
  the version, the build, who made it, its source, and the licence of every
  component it is made of (#1453).

- **The web application says that it is a beta.** A BETA stamp at the end of
  the menu bar says, when pointed at, that Assurance Forge is still being
  tested, and when clicked, where to report a problem on GitHub.

### Changed

- **A GSN Metamodel file no longer marks every node.** Opened read-only,
  its notes about the file's format that the diagram already draws as they
  say (each element's `xsi:type` and GSN class, a GSN attribute drawn as its
  decorator, a line into a Context, Choice or AwayContext) are information:
  still in Problems with their element and line, but no longer marking the
  canvas. Only what is about the argument, such as a Strategy between two
  Goals, or content that is not drawn, still marks a node (#1023).

- **Rows are 24 pixels high.** Menu items, the rows of the Case Explorer and
  the Argument Navigator, and the rows of the Problems, Review, Evidence,
  Glossary and other lists are 4 pixels taller, so each is large enough to
  press on its own (WCAG 2.2 2.5.8, Target Size). The text keeps its size,
  and fewer rows fit in a panel (#1292).

- **A mouse's wheel zooms the diagram.** It zooms about the pointer, as
  Ctrl and the wheel did; a touchpad's two-finger scroll still pans, Shift
  and the wheel pan sideways, and a pinch zooms. The two are told apart by
  the wheel's steps, so a mouse that scrolls in small steps (on macOS, most)
  still pans, and Ctrl or ⌘ with its wheel zooms. On a touchscreen, the
  zoom of a pinch now stays when one finger lifts before the other (#1303).

- **A case of several modules opens on its modules.** Opening it, and
  choosing its file's row in the Case Explorer, shows the case's
  architecture view; a case of one module still shows its argument. The
  whole case drawn on one canvas is **Whole Case View** on the file's row's
  menu, beside **Architecture View**, the one shown checked (#1304).

- Element Properties ▸ Review: each pass (Wording, Structure, Sufficiency, Reasoning) can be marked **Nothing found**, and the mark removed, from its own row, without the review packet; what a pass covers is behind its (?). **File finding…** and **File as finding…** are one command, **New finding…**, which on a pre-check candidate starts from that candidate. The section's commands are grouped, what you do by hand and what you ask an agent, and **Ask an agent to review…** and **Ask an agent to challenge…** carry an agent mark there and in a node's menu (#1305).

- A text with no language is read as English: Element Properties shows it in the English field, and an untagged name as English in its language choice. Nothing in the file changes until the text is edited or its language chosen, which tags it English (or the language chosen). **Edit ▸ Set language of untagged texts…** has left the Edit menu (#1307).
- A text with no language is marked English (`lang="en"`) wherever it is shown, as Element Properties reads it: the Argument Navigator, the Case Explorer, the Evidence tab, the problems and status messages, the canvas's words and the exported website kit. A term's text stays in no language. Nothing is written to the file (#1307).
- Problems says when a case has texts with no language (AF-LANG-001, information), and its repair, **Set language of untagged texts…**, opens the dialog that tags them with the language you choose (#1307).
- **Use pattern…** builds a pattern's texts with no language tagged English, the language they are read in, so a case made in the editor does not then say it has texts with no language. The pattern's copy in the case keeps them as the pattern has them (#1307).
- Clearing a text's field now removes its value: the saved file holds no
  empty value for that language, and a description left with none is
  removed (#1307).

- **A mouse's wheel zooms an interactive export too.** In a diagram exported
  as an interactive page, the wheel now does what it does on the canvas: a
  mouse's wheel zooms about the pointer, a touchpad's two-finger scroll pans,
  Shift and the wheel pan sideways, and a pinch, or Ctrl or ⌘ with the
  wheel, zooms as fast as on the canvas. Where the page scrolls (a narrow
  window, or a website kit's diagram on its page), the wheel still scrolls
  it (#1318).

- **A goal with nothing under it is listed once.** The Claims and evidence
  tab no longer adds its own problem for such a goal, nor a Claims and
  evidence filter to the Problems panel: SCCG's pre-checks already list
  each claim with no evidence below it as a candidate for EV.1. A counter
  goal with nothing under it, which EV.1 does not cover, is now listed as
  information whether the tab is on or not, as GSN asks a
  challenge to be argued and evidenced; not once the challenge is defeated
  (#1329).

- **The Problems panel hides a kind of problem, not a checker.** The
  Argument, File, Diagram, Evidence, Glossary, Guidelines and Review
  toggles are gone; the severity toggles stay. To quiet a kind, right-click
  a problem, or press Shift+F10 or the Menu key, or use the ⋯ on the chosen
  problem, and choose Hide problems like this: every problem of that code
  goes, and its marks on the diagram. The line under the toggles says how
  many are shown, and Hidden kinds lists each kind hidden, by its words and
  code, to show it again; Show all brings back everything. Source filters
  kept from before are dropped once, the severities kept, so problems a
  source hid are listed again (#1329).

- **DATUM 0.4.4.** A menu item's shortcut is no longer read as part of its
  name; a field's error that comes while it has the focus is said once; the
  row a context menu is open for is outlined. In a menu where only some
  items have an icon, every label now starts after the icon's room: with
  agents reachable, the diagram's context menu, whose "Ask an agent to …"
  items have icons, moves all its labels right and is wider
  (lasrod/datum-ui#241, lasrod/datum-ui#251, lasrod/datum-ui#252,
  lasrod/datum-ui#248; #1390).
- **Enter on a refused name sends it again only once it is changed.** In a
  case with two languages, a name refused when Enter was pressed, and
  pressed Enter on again unchanged, stays marked and is not sent, even
  after the case has changed; change it, or press Escape and type it again
  (lasrod/datum-ui#255; #1390, #1394).

- **A selected node is outlined twice.** Its outline is doubled, a second
  thin line just inside it, in place of a heavier outline, so a selection
  is seen without its colour and the node keeps its size, as DATUM draws a
  selection; in forced colours too, and in the interactive diagram an
  export makes (#1391).

- **A description's commands are DATUM's field actions.** In Element
  Properties, the "⋯" on a description's field is quieter until it is
  pointed at or focused, and is reached after the field's (?) and before
  its text. **Add a language…** and **Add a description** are text actions
  under the text, not buttons (#1393).

- **Reviews use the Safety Case Core Guidelines 0.12.2.** A claim is now
  reviewed against 35 guidelines, with the new EV.10 (name and locate the
  evidence; do not restate it) and SU.7, and a strategy's and a piece of
  evidence's review gains EV.10. A node with several parents or strategies
  now gets them all in its review packet instead of none, and a confidence
  claim's packet says which assurance claim point it is about and the
  context it inherits through it. A list too long for SCCG is cut at its
  limit and the packet says how many were left out. A pass marked as having
  found nothing before the update, whose check has since gained a
  guideline, is shown as stale, so it can be marked again (#1397).
- **The Problems panel's guideline checks follow SCCG 0.12.2.** Evidence
  that cites nothing is now a candidate for EV.4 and EV.7; a test, source
  or data file, or any file but a document, is a precise citation wherever
  it is, and a file path in the evidence's text counts; a dated reference
  is fixed for EV.8; a counter goal under a claim no longer makes it an AR.2
  candidate; and a claim whose support goes into a module the case does not
  hold is no longer an EV.1 candidate. A web address's host, or a location
  such as `intranet.example.com`, is never taken for a file (#1397).
- **A piece of evidence is reviewed within the scope of the claim it
  supports.** Its review packet now carries the context and assumptions
  inherited from above, each saying through which claim it comes, and a
  justification's packet carries them too. A node with several parents,
  such as evidence shared by claims of different scopes, inherits along
  every branch, each item naming the parents it comes through, where its
  packet said before that this was not built. A counter goal or counter
  evidence is no longer listed among the children of what it challenges:
  it is reviewed in its own packet, with what it challenges as its parent
  (#1397).

- **A finding cites one guideline.** As SCCG 0.12 asks, the finding dialog
  chooses one guideline, and a finding with several, from an agent or the
  interface, is refused. A finding saved before SCCG 0.12 citing several is
  kept as it is and tagged "before SCCG 0.12"; editing it means choosing the
  one it cites (#1397).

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

- **A review packet names the type of every element it lists.** A module
  or contract reference and a choice are now typed by their GSN names,
  where the packet gave no type, and a term with no definition has an empty
  one, so every packet has the shape SCCG 0.12.2 publishes (#1397).

- **DATUM 0.5.0.** Tab and Shift+Tab in an open menu close it and move on.
  A button that opens a menu shows its arrow at its end, after its words.
  Stop citing is one button at the end of the field's label row, not a menu
  of one item. In forced colours the diagram's focus ring is one 2px ring
  (lasrod/datum-ui#273, lasrod/datum-ui#281, lasrod/datum-ui#309,
  lasrod/datum-ui#290; #1426).

- **Claims and evidence: each piece and argument is a list item.** A screen
  reader counts the pieces in a cell, and moving along a row's references
  with ← and → reads each with its marks (counter evidence, defeated) and
  its text. The piece, Justification or ACP you chose from a row is marked
  in it while the row stays chosen. A long note wraps beside its piece,
  not under the identifiers (#1444).

- **DATUM 0.5.1.** A field's command button (such as Stop citing) now sits
  on its label's line, and Shift+Tab from a menu opened on the diagram goes
  back to the control before the diagram (#1445).

- **A new case opens ready to type.** New case selects its Goal G1 and puts
  the cursor in its statement. A double-click on a node takes you to its
  Element Properties, as Enter does (#1449).

- **A node's context menu is shorter.** It offers Goal, Strategy, Solution
  and Context first; the other kinds, away elements, a module reference,
  Use pattern… and Instantiate… under Add; and the counter goal, counter
  evidence and Mark Defeated under Challenge. The empty canvas's and a
  line's menus are as they were (#1450).

- **The Problems tab counts errors and warnings only,** as the status bar
  does. Information, guideline candidates among it, is still listed in the
  panel and counted there (#1455).

- **DATUM 0.6.0.** In Safari, a segmented choice (such as Support or the
  theme) keeps its focus ring after an arrow key moves it (#1461).

### Removed

- **Architecture View is gone from a case's row's menu.** Choosing the row
  shows it already. A module of modules that holds an argument keeps the
  item, since its row shows the argument (#1306).

### Fixed

- **A diagram with many assurance claim points and balls is laid out
  faster.** Each place tried for a point's square or label, or a ball's
  label, is checked only against the nodes, lines and marks near it, and
  every mark goes where it went before: at 5,000 nodes with a point and a
  ball on most lines, drawing the diagram again after an edit takes about a
  seventh of the time it did (#858).

- **A GSN Metamodel file open read-only no longer offers edits in the
  Glossary or the Evidence register.** Add term, Add category and Remove are
  unavailable and say why; a term or a category shows its values, as
  Element Properties shows a node of the file; and Enter on a row of
  evidence no longer offers to edit its location (#972).

- **A problem mark no longer covers the end of a defeated node's cross.** On
  the diagram and in the interactive export, the mark of a defeated node
  with a problem moves down the node's outline, or above its corner where
  there is no room, until it is clear of both strokes; the cross is drawn
  whole, from corner to corner (#1035).

- **Node outlines and lines are crisp at every zoom and screen.** The
  straight sides of a node's outline, a line's straight runs, the selection
  and focus outlines and the proposal and review marks are drawn on whole
  device pixels, as the underlines already were, instead of blurring over
  two at a fractional position or scaling. A 1px line is as heavy as the
  underline beside it, and a selected or hovered one stays a whole multiple
  of it (#1090).

- **A name refused while the one before it is on its way no longer shows the
  name before both.** In a case of two languages, Element Properties shows
  the name still on its way, also where the panel is drawn anew, and the
  name before typed back is sent (#1271).

- **Element Properties lines up its texts.** A Location read only, in another
  language or none, is in the monospace face as the Location field is, with
  its label on its first line; the links under a Location or a description
  start at the field's text, and stay close to their field in a case of two
  languages; and in Add a module reference, Joined is spaced from the Module
  field as fields are in the other dialogs (#1272).

- **A label in Element Properties is on its value's first line.** A text
  shown read only beside its label, such as the Resource a Solution cites,
  had its label between its lines when it wrapped (#1281).

- **A text refused while the one before it is on its way no longer shows the
  text before both.** A single-line field of Element Properties, a name in a
  case of one language included, shows the text still on its way, also
  where the panel is drawn anew, and the text before typed back is sent
  (#1286).

- **The Argument Navigator says what the diagram draws.** A screen reader
  hears each row's kind, its marks (undeveloped, to be supported by
  contract, uninstantiated, public, away, defeated), whether it is in its
  parent's context or challenges it or the line to it, whether that line is
  defeated or not drawn as GSN, and its errors and warnings, in English and Japanese. Support,
  the usual line, goes unsaid, but for a context, assumption or
  justification that supports its parent. Typing a letter in the Navigator
  goes to the next row whose text starts with it, or whose identifier does
  when the row has no text; it no longer matches the identifier of a row
  that has text (#1294).

- **A selected node is seen without its colour.** On the diagram, the
  selected node's outline is now twice as heavy as the others, in the light
  and dark themes as it already was in forced colours, so the selection no
  longer depends on telling two blues apart. Nothing moves and the shapes
  are unchanged (#1296).

- **Your name for reviews says what it is to the browser.** The field now
  asks for a name (`autocomplete="name"`), so a browser or an assistive
  tool can fill it in (#1297).

- **Element Properties' read-only values and SCCG role are read with their
  names.** A screen reader now hears each value Element Properties shows
  read only (Type, Module, Pattern, Term and the rest) as part of a group
  named by its label, and the SCCG role as "SCCG role: Claim" (#1298).

- **A refused ID or name is said at its field, and what you typed stays.**
  In Element Properties, an ID or name that cannot be used (for example,
  one another element of the module has) now stays in the field while the
  field is in view, marked invalid, with the reason under it, so you can
  correct it. Escape puts the old text back (#1300).

- **New Contract Module… says what to do.** Its dialog says to choose at
  least two modules for the contract to relate, beside the list and on
  Create, and a (?) beside the list says what a contract module is. In a
  case of fewer than two modules the menu item is unavailable and says a
  contract needs two modules to relate (#1308).

- **An argument interface's row shows its module.** Choosing it shows the
  module the interface belongs to, the elements the interface publishes in
  full and the rest faint, so the canvas always shows what the selected row
  names, and the Diagram / Table switch no longer stays from a contract
  module chosen before (#1309).

- **A web address in Element Properties keeps its arrow beside it.** Where
  an address ends at the end of a line, its arrow no longer stands alone on
  the next line, or covers the last character in Firefox; and a Location
  read only, in the monospace face, breaks between any two characters, as
  an address does, so it fills its lines. Both come with DATUM 0.4.2
  (lasrod/datum-ui#238, lasrod/datum-ui#239; #1310).

- **A location, an identifier or a code shown read only breaks as an
  address.** In a case of one language a Location broke as prose, after a
  hyphen; it now breaks between any two characters, as it does in a case of
  two. The codes the view gives an element break between codes, not inside
  one (#1311).

- **A public element is no longer listed as something the diagram does not
  draw.** Problems listed each interface of a modular case, and each of its
  citations, as "a kind the diagram does not draw" (AF-VIEW-006), though the
  diagram shows them as the public decorator on the element they publish,
  and Make public added two such problems. They are no longer listed; an
  interface or a citation that publishes nothing still is (#1327).

- **The review's Markdown is downloaded as Markdown.** In the browser,
  Export Review as Markdown… sent the report as XML, which a browser or a
  save dialog could take for an XML file; it is now sent as Markdown, as
  Export Findings as Markdown… already was (#1342).

- **A selected choice is seen without its colour.** On the diagram, a
  selected choice, GSN's solid diamond, is now ringed by the selected
  outline, with a narrow gap of the ground between, in the light and dark
  themes and in forced colours. A heavier outline, as other nodes have when
  selected, does not show on a solid diamond. Nothing moves, and the ring
  is not drawn in an export (#1353).

- **A repair that would be refused is no longer offered.** Removing a line
  that is the only one making a Solution or a Context what it is, such as
  the line from an away goal to its context, is shown in the Problems panel
  as not available, with the reason, instead of being offered and then
  refused when chosen (#1365).

- **An agent can no longer give an away element its own text.** A proposal
  that sets the identifier, name or statement of an away element of a
  linked file, including one the same proposal adds, is refused when it is
  made, as the same edit is refused in the application. The diagram draws
  only the cited element's text, so an own text would be stored but never
  shown (#1366).

- **The (?) beside Split and Module sits on its word's line.** In
  Diagram as SVG… the (?) by Split was 2px above the word; it is now level
  with it, as the add-away dialog's (?) by Module is, and pressing either
  never reaches the choice under it (#1392).

- **Support's (?) is inside its choice.** In Element Properties, Support's
  word and (?) are now the choice's own legend, 4px over it as the other
  labels are, and a screen reader meets the (?) within the "Support" group,
  with no stray character before it (#1395).

- **In Safari, the (?) over Support and Split no longer covers the choice
  under it.** WebKit left out the space between the label and the
  segments, so pressing the top of None, Undeveloped or a Split segment
  could open the tip instead (#1442).

- **Claims and evidence: a long ACP label no longer squeezes its note.**
  "on Sn1" beside `ACP2[FmeaConfidence]` read one letter a line; the note
  now keeps its width and the label wraps at its bracket (#1447).

### Security

- **Always for this client can be withdrawn.** View ▸ Agents (MCP)… lists
  every agent you always allow to file under **Always allowed to file**,
  whether it has called in this session or not, with agents on or off, and
  **Ask before filing** beside it withdraws that at once: its next filing
  asks you again. The desktop's security event log records the withdrawal.
  Before, only clearing every setting withdrew it (#1280).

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

[Unreleased]: https://github.com/lasrod/assurance-forge/compare/0.11.0...main
[0.11.0]: https://github.com/lasrod/assurance-forge/releases/tag/0.11.0
[0.10.0]: https://github.com/lasrod/assurance-forge/releases/tag/0.10.0
[0.9.0]: https://github.com/lasrod/assurance-forge/releases/tag/0.9.0
[0.8.0]: https://github.com/lasrod/assurance-forge/releases/tag/0.8.0
[0.7.0]: https://github.com/lasrod/assurance-forge/releases/tag/0.7.0
[0.6.0]: https://github.com/lasrod/assurance-forge/releases/tag/0.6.0
[0.5.0]: https://github.com/lasrod/assurance-forge/releases/tag/0.5.0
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
