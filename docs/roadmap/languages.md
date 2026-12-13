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
| LG4 | **The second language is read from the file** as #523 decided: the language other than English its texts hold; when they hold none, the interface language if it is not English. Nothing new is stored | #523: "the list of a case's languages is read from the file, with nothing new stored" |
| LG5 | **What is shown when the interface language has no text** (T3 changed): the value in the interface language, else the English one, else the first. Element Properties says when a statement is shown in another language (the field's language label); **the canvas draws no mark for it** | Q10 answered by the proposal ("a clearly identified English fallback"). The 9 December rule that SACM-only facts go in Element Properties, never as new marks on the canvas, keeps the label off the diagram |
| LG6 | **A name takes the language it is typed in** (option (b) below). A name holds one language (SACM 2.3, T2): the name field has a language choice, English or the second language; the new name replaces the old one and takes the chosen `lang`, and Undo brings the old one back | Decided by the maintainer on 13 December 2026 (Q8). Every tag stays truthful (LG1), and a Japanese author can work in Japanese |
| LG7 | **One rule for every text:** statements, a pattern's topics (W77), a participant's text (W78), a glossary term's definition, and any other description the application edits. An agent over MCP reads both languages with their `lang`, as `element` does today, and a write says the language it writes (`setText` with a language, refused when the language is not one of the two); MF22's reading language is unchanged. An export shows the interface language with LG5's fallback | The proposal's §1 and §6 (writes identify the target language); the "core sends codes" and "desktop and web" rules |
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

### Not in 1.0

Everything below needs a place to keep information the SACM file cannot
hold, and that is not decided (the proposal's §7). It is the proposal's own
open questions 1 to 4 and 6; question 5 (fields and presentation) is the
1.0 part above.

## After 1.0

| # | Part of the proposal | Waits on |
|---|---|---|
| LA1 | **Where language records live** (the proposal's §7, open question 2): the configured second language, which text was translated from which version, context links, and review history. Candidates: the review report (RR1, a new version), or a SACM extension under an Assurance Forge convention (which revisits the no-vendor-encoding rule). What travels with a SACM file alone, reported as unknown when absent | A decision; every row below needs it |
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
   as #523 decided; a setting that chooses it would need LA1 first.
