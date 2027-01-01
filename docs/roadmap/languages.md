# Languages: a case in English and one more language

**Authority: plan, decided.** This page splits the maintainer's proposal of
13 December 2026 on #837 ("English-required SCCG review, dual-language
authoring, and traceable translation") into what 1.0 builds and what waits
until after it. The maintainer decided the split and LG1 to LG8 on 13
December 2026 (see [Decisions](#decisions)); LA1 to LA9 stay the proposal's,
to be designed after 1.0. Once the 1.0 part is built and
checked, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and the mapping record, and this page keeps only the after-1.0 part.

Tracked in issues #837 (typing in one language replaces another) and #523
(editing an argument in several languages). It builds on the #523 decision
of 5 December 2026: names stay in one language, descriptions can be edited
in each language, and a case's languages are read from the file with nothing
new stored.

## The need

A case can hold its texts in more than one language: SACM 2.3 gives a
`description` several values, each with its own `lang`, while a `name` holds
one. Today the editor writes a statement into the value it shows (W17 of
[the mapping record](../standards/sacm-gsn-mapping.md)). When the interface
is in Japanese and the case holds only English, the value shown is the
English one, so typing Japanese replaces it and the Japanese text keeps
`lang="en"`. The English is gone and the new text is mislabelled, against
"never silently change an argument". The same rule (W77, W78) applies to a
pattern's topics and a participant's text.

## What 1.0 builds

The smallest part of the proposal that ends the loss and the mislabelling,
and gives one consistent rule for every text the application edits. No new
file format and nothing stored that SACM 2.3 cannot hold.

| # | Rule | Why |
|---|---|---|
| LG1 | **An edit never replaces or mislabels another language's text.** Editing a description writes the value whose `lang` is the language being edited. When the description holds no value in that language, a new value with that `lang` is added beside the others, which are kept as they are. This replaces W17's "replacing the content of the value T3 reads", and W77 and W78 follow it | The bug of #837; the proposal's §1 ("editing a fallback would not silently replace another language's value or mislabel the new text") |
| LG2 | **The language edited is chosen, not taken from the interface.** The interface language changes menus and labels only. Element Properties shows the description of **English and one second language** as two fields, each labelled with its language (Description · EN, Description · JA), and the user types in the one they mean. Languages the file holds beyond these two are kept, shown read-only, and never removed | The proposal's §1; Q9 answered as the proposal narrows it |
| LG3 | **English first.** A case's first language is English: a new case's first text is tagged `en` as today, and English is the language every other one falls back to | The proposal's purpose: English is the primary representation |
| LG4 | **The second language is read from the file** as #523 decided: the language other than English its texts hold; when they hold none, the one the user chose for the session ([below](#choosing-the-second-language-1322)), else the interface language if it is not English. Nothing new is stored. Only the case's own texts count: those inside a pattern's copy in it (TP14) are the pattern's, never edited or tagged, so they set no language the case is written in ([below](#a-patterns-copy-1222)). In a pattern file every text counts. **The name of a package does not count** (decided by the maintainer on 27 December 2026, #1772): Assurance Forge gives a new case, the first glossary and the first evidence package a name in the interface's language, which says nothing of what the case is written in. The file is still read in that language, and a package's description counts | #523: "the list of a case's languages is read from the file, with nothing new stored" |
| LG5 | **What is shown when the language read has no text** (T3 changed): the value in the language the case is read in, else the English one, else the first. The case is read in the language the switch is on, which starts by the interface's and is then the user's to choose ([#1690](#one-switch-in-element-properties-1454-built)). Element Properties says when a statement is shown in another language (the field's language label); **the canvas draws no mark for it** | Q10 answered by the proposal ("a clearly identified English fallback"). The 9 December rule that SACM-only facts go in Element Properties, never as new marks on the canvas, keeps the label off the diagram |
| LG6 | **A name takes the language it is typed in** (option (b) below). A name holds one language (SACM 2.3, T2): the name field has a language choice, English or the second language; the new name replaces the old one and takes the chosen `lang`, and Undo brings the old one back | Decided by the maintainer on 13 December 2026 (Q8). Every tag stays truthful (LG1), and a Japanese author can work in Japanese |
| LG7 | **One rule for every text:** statements, a pattern's topics (W77), a participant's text (W78), a glossary term's definition, and any other description the application edits. An agent over MCP reads both languages with their `lang`, as `element` does today, and a write says the language it writes (`setText` with a language, refused when the language is not one of the two); MF22's reading language is unchanged. An export shows the texts in the language the diagram does (#1690), its own words in the interface's | The proposal's §1 and §6 (writes identify the target language); the "core sends codes" and "desktop and web" rules |
| LG8 | **Files already mislabelled** (Japanese under `lang="en"`) are read as they are. 1.0 does not guess and does not repair them: a text's origin cannot be told from the file | The proposal's §7: "checking only for an `en` tag is insufficient"; never silently change an argument |

Each rule changes the mapping record (W17, W77, W78, T3) and needs tests for
each kind of text, in the desktop and the web application, as the record
requires.

### Names (Q8), decided as (b)

A name holds one language, so whatever is typed replaces the name. Options:

- **(a) Names are written in English.** The name field is the English one;
  in the Japanese interface it is labelled Name · EN, and Japanese typed into
  it is the user's choice, tagged `en` as typed. Simple and matches LG3, but
  a Japanese-only author has to keep English names.
- **(b) A name takes the language it is typed in.** The name field has a
  language choice (English or the second language); the new name replaces the
  old one and takes the chosen `lang`, with Undo. The tag stays truthful, and
  a name can be in either language, but a case can mix languages across its
  names.
- **(c) As today.** The name keeps the `lang` it has; only the text changes.
  The tag can become wrong, as in #837.

Decided by the maintainer on 13 December 2026: **(b)**. It keeps every tag
truthful (LG1's principle) and lets a Japanese author work in Japanese,
while the proposal's English review needs only descriptions (§4).

### The interface (built)

Designed with DATUM's interaction designer and accepted by the maintainer on
13 December 2026 ("Accept all"); built with DATUM's `ChoiceField`,
`ReadOnlyField`, `Status` and the `language` of `Field` and `FieldLabel`
(DATUM 0.4.0-rc.10, its decision 0051). The page reads the two languages with
each diagram (`Core.editLanguages`) and passes, with every text it writes,
the language of the field it was typed in: English or the second language,
never the interface language unless it is one of them. A case in English and
German shown in Japanese is therefore written in English and German, and
nothing the page sends is refused with AF-EDIT-127. The code is
`ui/src/languages/languages.ts` (what each field is and writes) and
`ui/src/properties/LanguageFields.tsx` (the fields).

- **Element Properties has one switch** (#1454, decided by the maintainer on
  21 December 2026; built 23 December): EN and the second language, at the top
  of the panel, for every text in it. It replaces the stacked fields and the
  name's own choice described below, which the dialogs that ask a name keep.
  The Glossary and Pattern Properties have the same switch (#1570, decided by
  the maintainer on 24 December 2026).
  [How it works](#one-switch-in-element-properties-1454-built).
- **A description** (and every text held in several languages) is stacked
  fields, never side by side: Description · EN, then Description · JA (the
  second language), in that order whatever the interface language, each its
  own draft, commit and undo step. Each label shows the primary subtag in
  capitals; its name says the language in the interface's language
  ("Description, English", 「説明（英語）」), the full tag (`en-GB`) in its
  description; the control has `lang`. A case in English alone shown in
  English has one field, untagged, as before. The second
  language comes from the file, a choice in the File menu
  ([below](#choosing-the-second-language-1322)), or a Japanese interface
  (LG4).
- **Other languages** are rows read only under the two, always shown, each
  labelled with its language; one (?) on the first says they are kept as in
  the file and not edited here. They are not Tab stops.
- **A text with no language is read as English** (#1307, decided by the
  maintainer on 15 December 2026, replacing Q3's "never filled"): where the
  text holds no value tagged English, its first untagged value (no `lang`,
  or `lang=""`; not a term's text, L8) is the English field's, edited
  there, and shown by LG5 as the English one. Nothing is written for it
  while it is only read: the file does not change, so opening and saving a
  case changes no argument. It is tagged `en` when the user edits it (W17),
  or, for a name, when the name is edited or its language chosen in the
  name's choice, which shows an untagged name as English (LG6). Beside a
  value tagged English, or after the first, an untagged value is still a
  row read only in no language.
- **A name** (LG6) has its language choice before the text, shown only while
  the case has a second language: English, the second language, and the
  name's own language while it is another, so it can be kept; a name with
  none is chosen as English (#1307). A name not yet written starts on the interface language
  when it is English or the second, else English (Q4). Text and choice are
  one draft with DATUM's pending look: Escape puts back both, and Enter or
  the focus leaving both commits them as one edit and one undo step; a
  changed choice with the same text re-tags the name. A commit that changes
  the name's language says, under the field, "The English name was replaced"
  (「英語の名前を置き換えました」), with Undo and no confirmation (Q5). At the
  dock's usual width the choice is on its own line above the text, which
  then has the field's whole width; only where the text keeps 18em, at least
  that width, beside it do the two share a line, so a wider dock never shows
  less of the name.
- **Shown** (LG5): when the diagram shows a text in another language than
  the one the case is read in, the field (or row) whose value it shows
  carries the status "Shown" (「表示中」) at its label row's end, read as its
  description, "Shown in the diagram" (「図に表示中」). It goes once a value in
  that language is written.
  A name gets none. Nothing is drawn on the canvas. The read-only views (an
  away element, a node of a pattern's copy) show the same rows and mark for
  the values that hold text.
- **The same pattern everywhere a text is edited (LG7):** a statement, a
  choice's label and a solid ball's label (single line), a participant text
  (its read-only form in a case too), each of a pattern's topics, the
  aliases among them (held as language strings, R33), and its parameters'
  definitions are pairs; a pattern's name, a glossary term's name and a
  category's name take the name's control; a glossary definition is a pair;
  a term context's empty field shows its term's definition in that field's
  language, never another's; an evidence location is a pair (Q8: a
  `MultiLangString`, SACM 2.3 §12.10). An identifier, a version, a term's
  text and its source are in no language and are written as before.
- **A module's name (W58) has no language choice.** A module is renamed in
  Element Properties' Name field, with nothing selected (#2016), or from the
  Case Explorer's Rename Module… dialog, and `rename_module` takes no language: the name keeps its
  `lang`, as W16 says of a page that offers none.
- **The case's own name (W93) has one** (#1235): a module's name is its
  identifier, the case's is the case's text. Rename Case… in the Case
  Explorer offers the language before the name, by LG6's rule, where the
  case has two; in Element Properties it is written as a node's name is (#2016). The status says the name's new language when that is all
  that changed.
- **Japanese faces:** a Japanese value in Element Properties is drawn in the
  interface's IBM Plex Sans JP, which the browser fetches for the characters
  that need it (DATUM's fonts, by `unicode-range`), whatever the diagram
  shows; the diagram's measured faces are fetched only when the diagram
  draws Japanese.
- **Every list marks a text's language (#1171, WCAG 3.1.2):** where a
  case's name or statement is shown as text outside Element Properties (the
  Argument Navigator, the Case Explorer, the Evidence tab's name, statement,
  cited names and location, the Glossary tab's terms, categories and
  packages, a finding's statement in the Review tab, Element Properties'
  read-only name, the Goal's statement in Use pattern…), the text is a span
  of its own with its `lang`, so the row's other words, and an identifier,
  keep the interface's; a web address in a location is in no language, and
  its link keeps the interface's words. The core gives the language with
  each text in its derived views (`nameLanguage`, `statementLanguage`: the
  value shown, LG5). **A text with no language (no `lang`, or `lang=""`)
  is marked English, `lang="en"`, everywhere it is shown** (#1307, decided
  by the maintainer on 15 December 2026, replacing the 13 December "mark
  unknown, tag later"): it is read as English, as Element Properties edits
  it, so a list, the diagram's words and the website kit say so too.
  Nothing is written for it: this is how a text is marked when shown, not
  a tag, and the file changes only when the user edits the text or tags
  it. The core gives such a text's language as null, and the frontend and
  the website viewer mark null English (`langOf`, `speak`). A case written
  in another language with no tags is then marked wrongly until it is
  tagged, which Problems offers (AF-LANG-001, [below](#tagging-the-texts-with-no-language-1195-built)).
  A term's text is in no language, including a value read as its term's
  (an `ExpressionLangString`, L8), whatever `lang` it carries: a term's
  `value` is a `String` (SACM 2.3 §10.9). It takes `lang=""`, "unknown",
  never English: the core gives its language as `""`
  (`af_terms::text::NO_LANGUAGE`, `marked_language`), as it does for a
  term context labelled by its term's text, and the frontend passes
  `IN_NO_LANGUAGE`, as it does for a parameter's token. A value read only
  beside a value tagged English in Element Properties is still a row in no
  language there (above).
  The Claims and evidence tab, the away dialog, the contract table, Export
  SVG's split list and the module it names, Element Properties' term and a
  node's terms, Use pattern…'s texts (the intent, applicability and
  consequences, the top Goal's statement filled in, each ball's and
  alternative's statement and label, a choice's label, a parameter's
  definition), Element Properties' ball label and participant text shown
  read only, and a proposal's words in the Review tab (the texts it writes,
  a term or category it names, and a pattern's name, each in the language
  its command writes it: a term's or category's name first written in
  English, W16; a module's name added untagged; a name renamed in the
  language the rename leaves it in after the changes before it, LG6) do
  too (#1190).
  Status messages that add or remove a term or a category, remove a
  resource, or use, open or remove a pattern, and problem sentences that
  quote a resource's name, a term or an acronym, do too: each text in its
  own span within the interface's sentence (#1190). An acronym takes the
  language of the statement value it was found in.
  A module named as an identifier (MX5) takes no language, decided by the
  maintainer on 14 December 2026 (#1190): in a status, in a proposal's
  words, beside an away element, and in AF-GSN-016 and AF-GSN-026. Shown as
  the case's text, as in the Case Explorer, its name has its own.
  The interactive diagram and the website kit do too: their data says the
  language of each name, statement, row label, definition and evidence
  location, and of the case's names in a title, and the viewer marks them,
  and its own words with theirs, which a site's page need not be in
  (#1190). What their drawing holds is one picture to a screen reader, so
  nothing in it does, and a choice of their Diagram list that is more than
  one name of the case cannot: an option holds text alone.
  An accessible name holds no language of its own, so it leaves the case's
  text out where that text can describe the control instead, decided by the
  maintainer on 14 December 2026 (#1190, #1215): a term's controls and a
  parameter's buttons in their panels, a library pattern's actions, the
  canvas of a pattern's copy and the website viewer's drawing are named by
  the interface's words and described by the text shown beside them. A
  dialog's title that quotes the name of a pattern or a module is built of
  parts, the name in its language. Where DATUM takes a name as plain text,
  one still holds the case's text: the Case Explorer's menu, named for its
  row, and the (?) of a parameter in Use pattern…, which holds its token. A
  token, an identifier and a module named as one (MX5) are in no language
  and stay in the names that need them, such as a parameter's field.

### One switch in Element Properties (#1454, built)

Two fields for each text made the panel long, and which language was being
edited had to be read field by field. LG1 to LG8 hold as before: only what is
seen at once changed.

- **You edit only the language the switch is on.** Each text has one field.
  Where it is empty and the other language has a text, that text is a row read
  only under the field, with its language, "Shown" and its menu. Nothing says
  that the other language is unwritten while this one is written.
- **Where it starts,** once for each file opened: on the second language where
  that is the interface's and the file holds it, or the case is new; else on
  English. A case in English alone in the Japanese interface starts on English,
  or every field would look empty. It is not stored.
- **The diagram is in the same language** (#1690, decided by the maintainer
  on 25 December 2026): the core reads the case in the language the switch is
  on (`Core::read_in`), apart from the interface's, so the diagram, the
  Argument Navigator, the Case Explorer, the panels, the registers, the
  Assurance Overview, the Review tab's quotes and an export of the view all
  show the same one, with LG5's fallback. The interface's words, its dialogs
  and what the core writes with no language named keep the interface's; an
  agent keeps reading in the interface's too (MF22). The diagram is laid out
  again at the same revision, the selected node, or the one nearest the
  middle, kept in its place; nothing is edited and nothing is to be undone.
- **F8 swaps the two** (#1690) from the diagram, the Navigator, a panel or a
  field being typed in: what is typed is applied, and the focus goes to the
  same text in the other language. It does nothing with one language, under
  an open dialog or menu, while an input method composes, or for a held key's
  repeats, and says the language it chose to a screen reader. The switch
  shows the key, and Help ▸ Keyboard Shortcuts… lists it
  (`ui/src/languages/useLanguageKey.ts`).
- **What moves it:** the person; a text moved to the other language, which it
  follows; choosing the second language, or taking it back; and a command that
  goes to a name written in the other one. A change of the interface's language,
  another element, an undo or a proposal never does.
- **It is a view, not an edit.** What is typed and not applied is applied, in its
  own language, as the switch is used; a text refused is kept under its language.
- **A name** holds one language (LG6). In the switch's it is a field. In another
  it is read only, with "Replace with a Japanese name", which opens an empty
  field; its "⋯" marks it as the other language. Both are one edit and say so
  with Undo. A new name takes the switch's language, which replaces Q4's rule
  here. A name in a third language is read only in both positions. A name being
  replaced stays open as the panel is drawn anew at another width (#1251).
- **The switch stays in view** as the panel scrolls, and what the keyboard
  focuses is scrolled clear of it, whichever box scrolls (WCAG 2.4.11).
- **The Glossary and Pattern Properties have it too** (#1570): in the
  Glossary over the detail of the term, category or glossary selected, in
  Pattern Properties at the top of the panel. It is one choice, so the
  switches of two panels seen at once always agree, and a text is in the same
  language wherever it is edited. A category added is named in the switch's
  language, in words of it; where the interface has no words in it (German), in
  English, which the switch then moves to. And a parameter declared takes the focus to its
  definition in it.
- **It is drawn** where the case has a second language and an element or a
  package is shown, read only too; not for a line or an empty panel.
- `ui/src/languages/languageView.ts` holds the rules,
  `ui/src/languages/LanguageSwitch.tsx` the control, and
  `ui/src/languages/useCaseLanguages.ts` its state.

### Changing a statement's language (#1307, built)

Decided by the maintainer on 15 December 2026 (option A of the interaction
designer's mock-ups, with three answers). A statement's text held under the
wrong language is moved, not typed again.

- **The menu.** Each of a statement's fields and rows that holds text has a
  menu named for the text and its language ("Language of Description,
  English"), a "⋯" button at its label row's end until DATUM's field label
  can hold the language code as its trigger (lasrod/datum-ui#250). A field
  with no text, a case with no second language and a view read only have
  none. It is in Element Properties alone; a pattern's topics, the
  Glossary's definitions and a location keep their fields as before.
- **A field** (English or the second language): Move to German, where the
  other field holds no text; where it holds one, Swap with the German text,
  and Move to German, replacing its text. Then Remove the English text.
- **A row read only** (another language, or a second value in no language):
  Make this the English text, Make this the German text, each replacing the
  text there; never a swap. Then Remove the French text (Remove the text in
  no language). Of two rows in one language, or in none, only the first has
  a menu: the core finds a value by its tag, so the second's would act on
  the first.
- **One edit, one undo step each**, made by the core: `setStatementLanguage`
  (element, `from`, `to`, `whenHeld`: refuse, swap or replace, AF-EDIT-135
  when refused) and `removeStatementText` (element, language), AF-EDIT-134
  when the statement holds no text in `from`. A value is named by its tag;
  an empty `from` names the first value in no language that is not the one
  read as English. `to` is English or the second language (LG7,
  AF-EDIT-127). The value moved keeps its place in the file; only its tag
  changes, and a value replaced is removed. An agent proposes the same two
  commands over MCP, on what the user says the text's language is, never
  on a guess from the words.
- **A replace says so** in a popup under the description's fields, covering
  none of them, with Undo and no confirmation (Q5's rule). Every action is
  said on the status line, with Undo there.
- **What the diagram shows (LG5).** A move or removal that changes the
  language the diagram shows the statement in (one that empties English in
  a case read in English) says so in the same words: "The diagram now shows
  the German text.", or "no description" when none is left.
- **Clearing a field removes its value**, as Remove does: the file holds no
  empty value (`content=""`), for every text held in languages (W17). A
  description left with no value is removed. Removing the English text is
  allowed, with Undo.

### Tagging the texts with no language (#1195, built)

**Left the Edit menu, offered in Problems (#1307, decided on 15 December
2026):** with an untagged text read as English, a separate command is not
needed for a case's own texts. The dialog, the core command and an agent's
`tagUntagged` are kept, offered as a fix for imported files: a problem,
**AF-LANG-001**, says the file has texts with no language ("The case has
texts with no language, so they are treated as English."; 「ケースに言語の
ないテキストがあるため、英語として扱っています。」), and its repair, "Set
language of untagged texts…", opens the dialog, which counts them. The
texts are those the dialog tags, but the names of packages alone do not
make the problem: the editor itself names a new case's argument package
and a module it adds with no language (W34, W51), and so named the case
too before #1772, and a case made in it is not one to tag. The problem gives no count, so it never disagrees with the
dialog's, which tags those names too. It is
**information**, not a warning: with the texts read as English nothing is
wrong, and most files carry no tags, so a warning would mark nearly every
case opened. It is in the File filter, about the file as read (source
`read`), about no element, and offers no repair on a file open read only.
An agent meets the code in `problems`, with its meaning. As built in
#1195:

"Tag later": **Edit ▸ Set language of untagged texts…**
(「言語のないテキストに言語を設定…」) gives every text of the case that
has no language the one the person chooses, one SACM edit per text and one
undo step (W92 of the mapping record). Proposed by DATUM's interaction
designer on 14 December 2026 and built as recommended; the choices the
accepted design did not settle are the maintainer's, in its pull request.

- **The texts** are those the application shows and writes in a language
  (LG7): each name, each value of a description (a statement), an evidence
  location, a ball's label, a pattern's topic and a participant text, with
  no `lang` (or `lang=""`) and reading as something. Never one already
  tagged (LG1), an identifier, a version, a term's text, a note, a tagged
  value of another kind, an `ExpressionLangString` (L8), or a pattern's
  copy in a case (TP14). A value is left as it is where its text holds a
  value in the language chosen already, or more than one with none: one
  text would then hold two values in one language (SACM 2.3 §8.5).
- **Nothing is chosen at first** (LG8): the dialog opens on "Choose a
  language", and the button that tags names the count, "Tag 11 texts"
  (「11 件にタグ付け」). Offered: English; the second language (the
  file's, else the interface's when it is not English); and, while the
  file holds no second language of its own, "Other language", a tag typed
  in a field that then takes the focus. A tag is checked once typing
  rests, the field is left or Enter is pressed, so "de-" on the way to
  "de-DE" is not called wrong; a character no tag has is said at once. A
  tag that is not well-formed (RFC 5646 §2.1) is refused, AF-EDIT-128. A
  language the file holds beyond the two is not offered: its texts would
  be read only (LG2).
- **Before it is made** the dialog shows how many texts have no language
  from the moment it opens, and once a language is chosen how many it tags
  and how many it leaves, with a (?) saying why; a screen reader hears one
  sentence when the count is in. The button stays in the tab order while it
  cannot tag, and says why ("Choose a language", "Checking…"). After, the
  status says "Tagged 11 texts as German." with Undo; with nothing left,
  the item is unavailable, "Every text has a language". No confirmation:
  it is one undo step.
- **The language chosen is English, the second, or, while the case has
  none, any well-formed BCP 47 tag**: tagging a German case `de` makes
  German its second language (LG4), so Element Properties then shows
  German's field. A language that would be a third, whose texts are read
  only (LG2), is refused, AF-EDIT-129: the dialog does not offer one, and
  an agent's proposal cannot make one, checked again as it is accepted
  (decided by the maintainer on 14 December 2026, #1219).
- **Counted when asked for**: how many texts have no language is counted
  as the menu bar is used (the pointer over it or the focus in it), once
  for each revision, again when an edit is made with a menu open, and for
  a language as the dialog asks; never after every edit on its own.
- **An agent** proposes it as `tagUntagged` with the tag the user named,
  never one guessed; the person accepts or rejects it.

### A pattern's copy (#1222)

Use pattern… puts the pattern in the case as a copy (TP14), whose texts are
the pattern's: none is edited (AF-EDIT-103) or tagged (W92). A pattern
written in English and Japanese therefore does not make Japanese the second
language of a case written in English, or in no language. Two lists are read
from a case, for two questions:

| The list | Reads | Answers |
|---|---|---|
| `af_terms::text::own_languages`, and `EditLanguages` made from it | The case's own texts, a pattern's copy and the names of packages left out | What the case is **written** in: the fields of Element Properties, the Glossary and the name's choice; which languages an edit, a proposal and Set language of untagged texts… take (AF-EDIT-127, AF-EDIT-129); `case_overview`'s `edit_languages`; and the language `open_case` reads a case in when none is asked (MF22), which would otherwise become the second |
| `af_terms::text::languages` | Every text of the file, a pattern's copy included | What the file can be **read** in: the languages `open_case` takes as `language` and `case_overview` names as `languages` (MF22), since a copy's diagram is shown too |

In a pattern file the two differ only in the names of packages: the whole
file is the pattern.

**The nodes a use builds are the case's own, and are built in the case's own
two languages alone** (W81, decided by the maintainer on 14 December 2026,
#1222): English and the second (LG4), as they are before the use. A pattern
in English and Japanese used in a case in English, or in German with no
tags, leaves no Japanese in the case's argument, so it makes no second
language; the pattern's copy keeps every language, and a later use takes
from it what the case is written in by then.

- **The second language is LG4's whole**, the interface language included
  where the case's own texts hold none but English: in the Japanese
  interface such a case is offered Description · JA, and a use fills it. A
  case that holds a second language of its own gets no other, whatever the
  interface's. An agent's `usePattern` is read with the interface's language
  too, not with the `language` it asks the pattern's texts to be read in.
- **Per text:** each description, and each note's and tag's content of the
  node, keeps its values in the two languages. One that holds neither is
  built with every value it has, so no text is emptied.
- **A value with no language is kept** (LG8), and is a text to read: a text
  with one untagged value and one in Japanese is built with the untagged
  one alone. Since #1307 it is built tagged English, the language it is
  read in, as is a name with none: the nodes a use builds are the case's
  own new text, so a case made in the editor holds no text with no
  language after a use (AF-LANG-001). Only a text Set language of
  untagged texts… would tag is (a note and another tool's tag are values),
  and only the value read as English. The pattern's copy keeps its texts
  as the pattern has them (TP14).
- **A name holds one value** and is kept in whatever language it is. A name,
  or a text that holds neither language, can therefore still make its
  language the case's second: it is then a text of the case's argument in
  that language, and there is no other to build.
- **The statement the Goal takes** replaces the Goal's own in every language
  (TP10), as before: what the Goal said in a language the new one is not
  built in would be another claim beside it.
- **A use asks what it asked before:** a parameter that only a language left
  out names is still asked, as the form is the pattern's, whatever the case.
- **Instantiate… keeps every language** of the branch it moves: its texts
  are the case's own already, and a language beyond the two is never removed
  (LG2).

### Choosing the second language (#1322)

Decided by the maintainer on 15 December 2026 (option B of the interaction
designer's three, yes to both questions), and built in 1.0:

- **File ▸ Add a second language…**, which is **Second language…** once the
  case has one, opens a dialog with a (?): English as the first language,
  read only, and a choice of the second: None (English only) where there is
  one to take back, ten common languages (German, French, Spanish, Italian,
  Portuguese, Dutch, Swedish, Japanese, Chinese, Korean), and Other
  language, a tag typed and checked as Set language of untagged texts…
  checks one. The primary action is named for the choice ("Use German").
  There is no Case Explorer item.
- **Element Properties offers no language** (#1482, decided by the
  maintainer on 22 December 2026): the choice is the whole case's, made
  seldom, so the menu alone has it. Add a language… under an element's
  first text, there until then, read as adding one to that element.
- **Chosen,** the fields of LG2 and LG6 follow (Name EN | DE, Description ·
  EN, Description · DE); the focus goes to the new language's field, and a
  popup there says the language can now be written, with Undo. The
  status bar shows it too, and says it where no such field is seen (nothing
  selected, the panel or its section closed, an element read only); it says
  English alone, and an Undo, always.
- **The choice is the session's, in the core** (`Core::choose_second_language`,
  `Core::clear_second_language`, in af-wasm and af-desktop), never stored in
  the file: the file holds the language once a text that is not a package's
  name is written in it, and
  LG4 reads it from there on the next opening. A choice with nothing written
  in it is taken back with None (English only) or Undo. `EditLanguages`
  says where `second` comes from: `file`, `chosen` (English alone too) or
  `interface`.
- **An explicit choice wins over the interface language** for the session,
  including after the interface language changes; what the file holds wins
  over both. Opening another case starts with nothing chosen.
- **Refused:** while the case's own texts hold a second language, any other,
  English alone included, is refused (AF-EDIT-132, with that language and
  how many texts hold it; untagged text counts as English, #1307). In a
  file that holds several, that is the one shown, so a choice never makes
  another of them the second and the texts in the one written read only.
  English is no second language (AF-EDIT-133); a tag that is none,
  AF-EDIT-128.
- **Taking the choice back is never refused,** and once a text is written
  in the language it has no effect: the file holds it, and LG4 reads it from
  there. In a file that already held several second languages, LG4 then
  reads the interface's if held, else the one most texts hold, which may be
  another; the texts in the one chosen are kept, and edited by choosing it
  again.
- **The write check (LG7, AF-EDIT-127) accepts the language chosen,** for
  the page and for an agent alike: `case_overview`'s `edit_languages` names
  it, and an agent's `setText` in it is not refused, as proposed or as the
  user accepts it (its proposals are made with it). An agent does not set
  the choice; the user does. A proposal filed in the language chosen and
  accepted after the choice is taken back is refused, as any write outside
  the two is.

### Not in 1.0

Everything below needs a place to keep information the SACM file cannot
hold, and that is not decided (the proposal's §7). It is the proposal's own
open questions 1 to 4 and 6; question 5 (fields and presentation) is the
1.0 part above.

## After 1.0

Tracked in #1172.

| # | Part of the proposal | Waits on |
|---|---|---|
| LA1 | **Where language records live** (the proposal's §7, open question 2): which text was translated from which version, context links, and review history. Candidates: the review report (RR1, a new version), or a SACM extension under an Assurance Forge convention (which revisits the no-vendor-encoding rule). What travels with a SACM file alone, reported as unknown when absent | A decision; every row below needs it |
| LA2 | **Origin of each text version**: human, agent draft, translation, revision, or unknown; a human submission not taken as proof of how it was written (§2) | LA1 |
| LA3 | **Translation through the user's agent** with the surrounding argument as context (§3): actions to translate an element, a branch, the English a review needs, or update the second language; stored as a stable version, never retranslated on read, an original never overwritten by a round trip | LA1, LA2; the agent's prompts and tools (MCP reference) |
| LA4 | **Review records per language** (§2): content review, translation equivalence, readability feedback and accepting an edit kept apart; nothing inferred about a person's approval from an agent's request | LA1 |
| LA5 | **SCCG reviews English** (§4): a review is refused while the English its scope uses is missing or out of date, naming the elements; review packets in English whatever the interface language; findings shown in both languages with one identity | LA1, LA2; today's review packet language |
| LA6 | **What a change makes outdated** (§5): a source change outdates its translation; a context change asks for a check; a translation's correction does not undo an English review; conflicting edits to both versions are surfaced, not resolved silently | LA1, LA2 |
| LA7 | **A Language source in Problems** (§6), with the same diagnostics over MCP: English missing or outdated, a second-language translation missing or outdated, context changed, versions in conflict, correspondence unknown; derived from the content, never a "resolved" flag | LA1 to LA6 |
| LA8 | **Exports** carry each language's status, and a Japanese export inherits no approval from English (§7) | LA1, LA4 |
| LA9 | **Repairing mislabelled files** (§7, open question 6): detection that helps a person, the origin left unknown | LA2 |

The proposal's candidate acceptance scenarios belong to these rows: the
first ("adding Japanese preserves existing English and correct language
tags") is 1.0's (LG1, LG2); the others follow LA1 to LA9.

## Decisions

Decided by the maintainer on 13 December 2026, each as recommended:

1. **The split:** LG1 to LG8 in 1.0, LA1 to LA9 after it.
2. **Names (LG6, Q8):** option (b), a name takes the language it is typed in.
3. **The fallback is not drawn on the canvas (LG5)**, by the 9 December rule;
   Element Properties says which language a statement is shown in.
4. **The second language is read from the file (LG4)**, with nothing stored,
   as #523 decided; a setting that chooses it would need LA1 first. On 15
   December 2026 (#1322) the maintainer brought the choice into 1.0 as the
   session's, with nothing stored, so it needs no LA1
   ([above](#choosing-the-second-language-1322)).

Decided by the maintainer on 15 December 2026 (#1307):

5. **A text with no language is read as English**, and nothing is written
   for it until the user edits it or sets its language in Element
   Properties. Adding a text in another language waits for #1172. Set
   language of untagged texts… leaves the Edit menu, and stays only as a fix
   offered for imported files.

Decided by the maintainer on 15 December 2026 (#1322):

6. **The second language is chosen in the File menu** (option B; Edit's
   until #1453, and Element Properties' too until #1482), for the session, nothing stored until a text is
   written in it; an explicit choice wins over the interface language, and
   one with nothing written in it can be taken back
   ([above](#choosing-the-second-language-1322)).

Decided by the maintainer on 15 December 2026 (#1307, item 1):

7. **A statement's text is moved to another language from its menu**
   (option A): move, swap, or move replacing; a row made the English or the
   second text; or removed; one edit and one undo step each, the same
   commands for an agent. Clearing a field removes its value
   ([above](#changing-a-statements-language-1307-built)).
