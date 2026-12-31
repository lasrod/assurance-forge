# Find: a search that helps people find what they are looking for (plan)

**Authority: plan, decided.** The maintainer approved this plan on 30 December
2026, all nine steps, and the marks on the diagram (FN14) on 31 December, once
the panel had been tried without them. Once all is on `main`, what was
decided is folded into the architecture's pages and this page is removed.

Written on 30 December 2026 against `main` at `6476aaac`. Tracked in issue
#1918.

## The need

> We need a search function for searching in cases. I don't want just a basic
> search. This should be a tool that helps users find what they are looking
> for.

There is no search today. In the browser, Ctrl+F opens the browser's own, which
cannot see text drawn on the canvas.

What people look for, the most valuable first:

| | Task | Example | Where a plain text filter fails |
|---|---|---|---|
| 1 | Go to a known element | "G23?" | G2 finds G20 to G29 and every text that names G2; two modules may each hold a G1 |
| 2 | Where a subject is argued | "sensor failure" | The words are seldom together in one text, and a hit has no place in the argument |
| 3 | What cites a piece of evidence | "TR-114" | A citation and a mention look the same |
| 4 | What is in a state | undeveloped goals under G4 | A state is not text |
| 5 | Something half remembered | "the goal about watchdog timing" | A typing error or another word order finds nothing |
| 6 | Whether something is there at all | "do we mention ISO 21448?" | An empty list reads as "absent" |
| 7 | A term, a finding, a problem, a module | "ASIL" | Each is in a panel of its own |

The sixth decides the most: in a safety case, "we found nothing" can become an
argument.

## How the plan was made

Codex (gpt-6.3-astra) and Claude (Fable) each answered one brief without seeing
the other's answer. They agreed on a docked panel, the whole case searched, no
AI model and no search library, and an empty result that says what was not
searched. The plan follows Fable's, with three things from Codex's: citations
told apart from mentions, following connections from a result, and a language
filter.

Both asked for every word of a search on one element. Tried on the braking
example with a rough script, **"sensor failure" then finds nothing**, though 20
elements hold one of the two words. With the rarest word first, the one element
about sensors leads those 20. So FN5 adds "Some of the words". Reading the
words of the goal above as well added almost nothing, and is left out.

Both also counted on the glossary's aliases. A term has one name and one text,
which join "FMEA" to its full name; an English term and its Japanese one are two
entries with nothing between them. So FN9 promises only the first.

### What the research says

| Source | What it says | What follows |
|---|---|---|
| [Teevan and others, 2004](https://www.microsoft.com/en-us/research/publication/perfect-search-engine-not-enough-study-orienteering-behavior-directed-search/) | People go to a known thing in small steps, by what is around it, and seldom jump | The list stays open, and each result says where it stands (FN1, FN11) |
| [Nielsen Norman Group](https://www.nngroup.com/articles/scoped-search/) | People forget that they limited a search | The whole case by default; each limit in sight (FN2, FN10) |
| [Sillito and others, 2006](https://www.cs.ubc.ca/~murphy/papers/other/asking-answering-fse06.pdf) | Programmers find a first point, then ask what is connected to it | Connections from a result (FN12) |
| [IBM DOORS Next](https://www.ibm.com/docs/en/engineering-lifecycle-management-suite/doors-next/7.1.0?topic=requirements-searches-artifacts-in-projects) | Its index leaves out common words, "no" and "not" among them | No word is left out: "not" changes a claim (FN4) |
| [McNamee, NTCIR-2](https://research.nii.ac.jp/ntcir/workshop/OnlineProceedings2/paul.pdf) | Pairs and triples of characters did equally well for Japanese | No Japanese dictionary (FN6) |
| [Meilisearch](https://www.meilisearch.com/docs/learn/relevancy/typo_tolerance_settings) | Tolerance by a word's length; on numbers it lets 2024 match 2025 | Never on a number or an identifier (FN8) |

## Decisions

| | Decision | Why |
|---|---|---|
| FN1 | **A Find panel in the left dock**, opened by Edit ▸ Find… and Ctrl+F (⌘F), which stays open while results are looked at. A second Ctrl+F in its field is left to the browser | A palette is gone at the first jump, when the next result is needed |
| FN2 | **The whole case is searched**, whichever module is shown, in every language a text is held in | People forget a limit they did not see |
| FN3 | **Results in groups, in this order:** the exact identifier, what cites it, all the words, some of the words, similar spelling, pattern packages. Each says its full count; none is cut off | What is certain comes before what is likely |
| FN4 | **A search is words with spaces between, and `"…"` for a phrase.** No other syntax, and no word ignored | Nobody in a meeting learns a query language |
| FN5 | **Some of the words:** what holds at least one, first what has the rarest words taken together (each counts for one over how many elements have it), each saying which words it lacks. A word that only joins a question ("how does the") is looked for and counts for nothing in this order | All the words alone finds nothing for "sensor failure" in our own example |
| FN6 | **Compared folded:** full and half width, case, hiragana and katakana, accents on Latin letters, and the forms of a dash or a quotation mark are equal, and a line broken within a Japanese sentence breaks no word; the case's text is never changed. A power, 10 with a raised 5, is not 105, and is found as 10^5. A Japanese word is found anywhere in a text; there is no dictionary | A safety case mixes them freely |
| FN7 | **An identifier or a number of a report** is found with or without its separators (TR-114, TR114; HW-FMEA-012, HWFMEA012), never by likeness: a number is found whole, not within another. A point within a number belongs to it: 5 is not found in 0.5, and each part of 6.4.2 is | G23 is not G230 or SG23, and 1.4 is not 1.45 |
| FN8 | **Similar spelling** is a group of its own, showing the word found: one mistake from 5 letters, two from 9, the first letter right, never in a number, an identifier or Japanese | Help that cannot be taken for a match |
| FN9 | **The glossary joins a term's name and its text** (FMEA and its full name), labelled as such. No other synonym | "Fault" and "failure" are different things in ISO 26262 |
| FN10 | **Filters are lists with counts:** type, state, module, language, under the selected element. Each chosen one stands by the field. Filters with no words list all they allow | Recognised, not remembered |
| FN11 | **A result says where it stands**, the text around the match and why it matched. Opening one shows the module that holds it | The whole case is hard to read when large |
| FN12 | **From a result**, its connections: what it supports, what supports it, challenges, citations | A hit is where the reading starts |
| FN13 | **An empty result never says "not in the case".** It says no match, what was searched and what was not: the contents of linked files | See the sixth task |
| FN14 | **Hits marked on the diagram**, all of them and not only the rows shown: a band outside the shape or along the line, thin where only some of the words or a similar one was found. Status, not notation: beneath the diagram, never exported. There while the panel is seen | Decided by the maintainer on 31 December 2026, having tried the panel: where the results are is seen at once, from far out too |
| FN15 | **No search library, no index and no model.** The texts are read at each search; the folded copy is made once a revision, in a crate of its own, `af-find` | The largest sample holds about 23,000 characters. A ranking nobody can explain is wrong here |
| FN16 | **An agent has the same search**, the tool `find`, with the same groups and the same words on what was not searched | One search, one answer |

## Steps

Each is a pull request that stands alone.

- [x] **1. The search in the core.** `af-find`: elements by identifier, by all
      and by some of the words, folded; `find` in `af-api`; the test set
      (`testdata/find/`).
- [x] **2. A search field in DATUM.** Raised and built there.
- [x] **3. The Find panel.** Results, opening one, Back, the empty result, both
      languages.
- [x] **4. Evidence**, what cites it apart from what mentions it. What cites
      it is a group when a reference (TR-114) or a document's whole name is
      typed; of any other word, a citation counts as a text.
- [x] **5. Filters with counts.** Any value of a list, and all the lists. A
      number is what its value would give alone in its list. *Under* goes on to
      the end of the argument: through an away element into the argument of what
      it repeats, through a module reference into the module, and to what
      challenges a line. A filter whose module or element is gone stays and
      allows nothing: dropped, it would silently widen the search.
- [x] **6. The rest of the case:** glossary, modules, relationships, findings,
      problems, proposals, pattern packages. Each opens where it is read: a term
      in the Glossary, a finding or a proposal in the Review tab with nothing
      previewed, a problem in Problems though its filters hide it. A problem is
      searched in the words the interface gives it, which hands them to the core
      in the language shown. What is drawn in a pattern package is a group of
      its own, after the case's.
- [x] **7. Word forms, the glossary's names, similar spelling.** A form (-s,
      -ed, -ing) and what the glossary joins count as the word, after the word
      itself, and the row says which. The glossary joins a term's name and its
      text, never its definition. Similar spelling is looked for only of a word
      that is nowhere in the case, which is still said to be not found: of one
      that is there, it would only add doubt.
- [x] **8. The MCP tool `find`.** The groups' results in one sequence, in
      pages, each with why it is there; the same filters. A value the case does
      not have is refused, as it would read as nothing there. Problems have
      their own tool, and `not_searched` says so. A page's cursor is of its
      search, and of the case and the review as they were.
- [x] **9. Connections from a result.** One step away, from the row's menu:
      challenges first, then what it supports and what supports it, its context,
      what it cites, what cites it, and what else cites the same document. An
      element without a name is told by the start of what it states. A
      challenge of a line belongs to the element the line leaves. What is
      defeated is listed and says so. A relationship with neither meaning is
      left out. Following one keeps the list, and Back returns to the result.
      An agent reads an element's relationships from `element`, not from `find`.
- [x] **After trying it: hits marked on the diagram** (FN14).

## How it is known to work

A test set of about 60 English and 30 Japanese searches on the samples, each
with what must be found. An agent judges first; the maintainer checks 10 to 15.

| Measure | Threshold |
|---|---|
| An exact identifier comes first | always |
| Every citation of a report is found | always |
| A subject: a right answer in the first five | at least 90% |
| What the groups before Similar hold, against the rules read plainly | nothing missed, nothing extra |
| One search at 10,000 nodes, in WebAssembly | 100 ms at the 95th percentile |
| An empty result says what was not searched | always |

## Left out

The contents of linked files, replacing, saved searches, regular expressions,
translation, and cases that are not open. The name and the description of the
case itself are not searched, which an empty result says.
