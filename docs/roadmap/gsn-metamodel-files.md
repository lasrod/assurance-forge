# Reading GSN Metamodel files

**Authority: plan, decided.** Written on 5 December 2026. The user decided
GM1 on its own on 5 December 2026, and accepted every other decision as a set
the same day; the mappings are in the
[mapping record](../standards/sacm-gsn-mapping.md). Each decision says who
settled it: **the standard** (cited), **the mapping record** (decided before,
cited by its row), or **decided by the user**.

## The need

Many SACM files are "GSN models built on SACM": they type elements with the
GSN Metamodel's classes, `xsi:type="gsn_:Goal"`, whose supertypes are SACM
classes ([mapping record](../standards/sacm-gsn-mapping.md), its opening).
Assurance Forge does not open them. Two files of libSACM's fetched corpus,
written by the EMF SACM implementation, are such files: they use SACM 2.2's
namespaces and the GSN classes of `http://acwg.org/3.0/gsn` (Goal, Strategy,
Solution, Context, Assumption, Justification, AwayGoal, Module, SupportedBy,
InContextOf), in EMF's XMI dialect (LIB-COMPAT-005).

## What stands in the way

- **The application reads strictly.** "A tolerant read waits for a case that
  needs it" (D8 of the [diagram plan](milestone-1-diagram.md)).
- **libSACM reads these files only in tolerant mode** (ADR 0044): EMF's XMI
  namespace and fragment paths (D1, D2), and a foreign class only when the
  application declares it a subclass of a SACM class
  (`ReadOptions::with_subclass`, D3). The class is then held as preserved
  content (`SacmElement::subclass()`), with the attributes SACM lacks; a
  tolerant save writes it back, a strict save refuses it. Discarding it is
  libSACM's LIB-EDIT-016, `edit::DiscardPreservedContent`, in sacm 0.7.0.
  Reading what is preserved, by value, is
  [libSACM#170](https://github.com/lasrod/libSACM/issues/170), in sacm
  0.7.1. Older SACM namespaces read in tolerant
  mode with SACM-XMI-002 (ADR 0041).
- **What the mapping record already decides.** Each GSN class's SACM class
  (mapping table: `[M]` for Goal, Strategy, Solution, Assumption,
  Justification, Module, ContractModule, the references, the away goal,
  assumption, justification and solution, SupportedBy and InContextOf, ends
  swapped); Context and Choice have none (`[N]`), AwayContext is contested
  (`[G]`). The three GSN namespaces, `http://scsc.acwg.gsn/2.0` (current),
  `http://acwg.org/3.0/gsn` (older) and `http://org.eclipse.acme/1.0/gsn`.
  The attribute table: `undeveloped` is `needsSupport`, `uninstantiated` is
  `isAbstract`, `toBeSupportedByContract` is `needsSupport` and a tag, and
  `isMany` and `isOptional` the multiplicity tag (PT2, PT4); `isPublic` is a
  citation in an interface (MX16, decided with the modular plan). Inside a
  GSN model, GSN Metamodel v2.2's OCL pins every declaration to `asserted`,
  so the GSN class says what the element is ("Recording the original GSN
  type").
- **What GSN Metamodel v2.2 cannot hold**: challenges, ACPs, defeat, choice
  cardinality and the rest of GSN v3 (gap report, rows 1 to 17). A file
  written in it never has them, and writing one would lose them.
- **What SACM 2.3 cannot hold of such a file.** Some of what v2.2 holds has
  no SACM 2.3 carrier: Context, Choice and AwayContext (above), and a
  Strategy's own `undeveloped` attribute (v2.2 Figure 2; gap row 15; since
  24 December 2026 a tag of our own, R39).
  Reading the file to draw it loses none of them, since libSACM keeps the
  subclass and its attributes as preserved content. Importing it into SACM
  2.3 would, unless each one is decided or the import refuses.

## Decisions

| | Question | Options | Recommended | Who | Why |
|---|---|---|---|---|---|
| GM1 | **What is built** | (a) nothing, as now; (b) **opened read-only**: drawn as GSN, reviewed, nothing saved over it; (c) **imported**: made into a SACM 2.3 case, saved as a new file, after the user has decided each thing SACM 2.3 cannot carry; (d) also written back as a GSN Metamodel file | (b), then (c); not (d), decided | **Decided by the user on 5 December 2026** (Q-GM1) | (b) is reading only, and so cannot change an argument. (c) is where meaning could change: it waits for the user's choices (GM5) and for libSACM's LIB-EDIT-016. (d) writes a format that cannot hold what the editor makes (gap rows 1 to 17), so every save would refuse or lose |
| GM2 | **How a file is read** | A tolerant read with the EMF dialect and a subclass declaration for each GSN class of the three namespaces, declared as its SACM class in the mapping table; a class with no SACM class (Context, Choice, AwayContext) not declared, so it stays preserved content | As listed | **The mapping record** for the classes; **decided by the user on 5 December 2026 (accepted as a set)** for the read | ADR 0044 D3 is built for exactly this: "The crate names no foreign class: an application gives its own declarations" |
| GM3 | **How it is drawn** | R1 reads a declared subclass as a recorded GSN type, as it reads `sacm.import.extensionType`: a `gsn_:Assumption` is an Assumption whatever its declaration says (v2.2 pins it to `asserted`). The GSN attributes held with it are read by the attribute table: undeveloped, uninstantiated, public, to be supported by contract, multiplicity. A Context, a Choice and an away context, which have no SACM class, are drawn neutral with a code; a Context's text is shown. A Strategy's `undeveloped` is drawn from the attribute held with it: the view only reads it, so it needs no SACM carrier | As listed | **The mapping record** for the attributes and the undecidable Context; **decided by the user on 5 December 2026 (accepted as a set)** for R1's extension | "Never invent a mapping"; Context "undecidable by design" |
| GM4 | **What a read-only file allows** | Everything that only reads: the diagram, the Argument Navigator, the problem list, review and its findings, the registers, an agent's read tools. No edit command; the status says the file is open read-only and why | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | One model: it is still the libSACM `Document`. The read-only state is the shells' and `af-api`'s, not a second representation |
| GM5 | **Importing** (step c) | File ▸ Import GSN Metamodel File…: each Context, choice and away context listed for the user to decide (a Context as the editor writes one, W5, or as a Claim; a choice as pattern plan PT10; an away context as MX7), then a SACM 2.3 case written to a new file the user names, never over the original, and read back strictly. A file with a Strategy marked undeveloped is refused, naming each such Strategy, until the user decides how that mark is carried (gap row 15, blocked); so is a file with any other GSN attribute the attribute table does not map. Read-back succeeding is not taken as proof that nothing was lost: the import checks each GSN attribute it drops | As listed, after GM1 (b) | **Decided by the user on 5 December 2026 (accepted as a set)** | "Never silently change an argument": a human in the loop resolves what a parser may not (mapping record, "Context — undecidable by design"). Dropping the subclass of an undeveloped Strategy would erase the mark, and a strict read-back of the result would still succeed.<br><br>**Replaced in part by the maintainer on 13 December 2026** (#1176): every Context is imported as W5 writes one, drawn as a Context, with no question; the "as a Claim" option is withdrawn, since a Claim cannot be drawn as a Context in SACM 2.3 (R5 draws an axiomatic Claim as a Justification, R6 an asserted one as a Goal), so it would change the argument drawn. A SupportedBy into a Solution is carried as an `AssertedEvidence` (E3). Choices and away contexts are listed as confirmation, each carried one way |
| GM6 | **What it needs of libSACM** | LIB-EDIT-016, dropping a declared subclass and keeping the SACM element, raised with libSACM's maintainer before GM5 ([libSACM#162](https://github.com/lasrod/libSACM/issues/162), "discard preserved content"; in sacm 0.7.0, taken on 9 December 2026, as `edit::DiscardPreservedContent`). The import also reads the preserved GSN attributes and the elements with no SACM class by value, [libSACM#170](https://github.com/lasrod/libSACM/issues/170), in sacm 0.7.1, taken on 10 December 2026 | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | libSACM deferred it (ADR 0044) and built it in sacm 0.7.0; reading the preserved values (#170) is in sacm 0.7.1 |

### Decided by the user

**Q-GM1. Should Assurance Forge open GSN Metamodel files, and how far?**
Decided on 5 December 2026: **(b), then (c)**: read-only first, imported
after libSACM's LIB-EDIT-016.
Files typed `gsn_:Goal` and so on are read by libSACM only in tolerant mode,
and the GSN Metamodel cannot hold most of GSN v3.

- (a) Not at all, as now.
- (b) **Recommended first.** Opened read-only: drawn, checked and reviewed,
  never saved over.
- (c) Also imported into a new SACM 2.3 case, the user deciding each element
  SACM 2.3 has no class for.
- (d) Also saved back as GSN Metamodel files.

## The goals

- [x] **GF-1.** Opened read-only (GM2 to GM4): the tolerant read with its
      declarations in `af-api`, R1's extension and the attribute reading in
      the mapping record, the read-only state in both shells and over MCP;
      fixtures written from the GSN Metamodel v2.2 specification, not copied
      from another tool's output (as the mapping record's interop fixtures
      are).
      **Built on 9 and 10 December 2026:** the read, R1's extension, the
      ends of SupportedBy and InContextOf swapped in memory, and the
      read-only state ("Read-only" in the status bar, `AF-OPEN-005` behind its (?) and in every agent
      answer's `of`; every edit refused with `AF-EDIT-126`, an agent's
      `propose` too; Save and Save As… unavailable, `AF-SAVE-013`), in both
      shells and over MCP, on `testdata/sacm/gsn-metamodel.xmi`. On 10
      December 2026, with sacm 0.7.1 reading preserved content by value
      ([libSACM#170](https://github.com/lasrod/libSACM/issues/170)): the
      GSN attributes drawn as the attribute table reads them (GM3), and the
      Context, Choice and AwayContext drawn neutral with their text, code
      and lines (`af_gsn::metamodel`), on
      `testdata/sacm/gsn-metamodel-attributes.xmi` too
      ([mapping record](../standards/sacm-gsn-mapping.md#gsn-metamodel-files-read-only-first-imported-later-decided-2026-12-05)).
- [x] **GF-2.** Imported (GM5, GM6), after libSACM#170. The
      fixtures include a file with an undeveloped Strategy, which the import
      refuses with the document unchanged and no file written. GM6's first
      step, [libSACM#162](https://github.com/lasrod/libSACM/issues/162)
      (discard preserved content, LIB-EDIT-016), is in sacm 0.7.0, taken on
      9 December 2026, and
      [libSACM#170](https://github.com/lasrod/libSACM/issues/170) (read
      preserved content by value) in sacm 0.7.1, taken on 10 December 2026.
      **Built on 13 December 2026** (#1176). The core
      (`af_gsn::metamodel::import`, `Core::import_questions` and
      `Core::import_gsn_metamodel`) makes the document read into a SACM 2.3
      case on a copy, by SACM operations: each Context as W5 writes one, a
      choice as PT10, an away context as MX7, a SupportedBy into a Solution
      as an `AssertedEvidence` (E3), the GSN attributes by the attribute
      table, each Strategy folded (W39), every preserved content discarded
      (LIB-EDIT-016), and the XMI read back strictly; refused, nothing is
      made and the file open is unchanged. The check that nothing was lost
      compares what the imported case draws with what the file draws, node
      by node and line by line. File ▸ Import GSN Metamodel File…, also
      offered from the Read-only status's popup, lists what refuses the
      file in a table, or each choice and away context as it is carried,
      and is skipped when it has nothing to list; the review held on the
      file is asked about first. The desktop application writes the case
      where the user chooses in its save dialog, which starts at
      `<stem>.sacm` beside the file (`<stem>-imported.sacm` when that is the
      file itself), refusing the file itself (AF-IMPORT-009) and, for a
      file citing others by a relative path, another folder (AF-IMPORT-010);
      the browser downloads `<stem>.sacm`, naming the files the case cites
      first (SF8). The case then opens in place of the file, editable. On
      `testdata/sacm/gsn-metamodel-import.xmi` and `gsn-metamodel.xmi`,
      refusing `gsn-metamodel-attributes.xmi` (its undeveloped Strategy
      S2), in `crates/af-api/tests/gsn_metamodel_import.rs`, the desktop's
      tests (`an_import_*`), `ui/src/modules/ImportDialog.test.tsx` and
      `ui/e2e/gsn-metamodel.spec.ts`.
      **Decided by the maintainer on 13 December 2026** (#1176), with
      GM5's replacement above: pattern notation in the file (an
      uninstantiated element, a ball, a choice) is imported into a case,
      not a pattern file; an away context is then drawn with the cited
      Context's identifier and text, its own kept in the file and not
      drawn (R12, R25); and the import refuses, rather than decides, an
      away element that is no citation, a line both many and optional, a
      choice not between one Goal above and Goals below, and an away
      context citing nothing it can carry. The interaction designer's
      proposal for the command and its dialog was accepted as a whole.

### The import's codes (GF-2)

| Code | Meaning |
|---|---|
| AF-IMPORT-001 | No longer sent since 24 December 2026 (#1636): a Strategy marked undeveloped, now carried by R39's tag |
| AF-IMPORT-002 | An element holds a GSN attribute the attribute table does not map: not one v2.2 Figure 2 gives its class, not an XML Schema boolean, or a line both many and optional; names the attribute |
| AF-IMPORT-003 | Content the read kept that the import does not carry: a class of another namespace, content SACM does not read, or a child of a Context, choice or away context other than its one name and its descriptions |
| AF-IMPORT-004 | The element or line cannot be carried (a line to a Context, choice or away context in a form its carrier does not take; a choice not one Goal above and Goals below; an away context citing no Context of the file in another module; a SupportedBy to a Solution holding more than its name), or the imported case would draw it otherwise than the file (an away element that is no citation among them) |
| AF-IMPORT-005 | A Strategy W39 does not fold into the inference above it; names W39's code |
| AF-IMPORT-006 | libSACM refused an operation of the import; names its code |
| AF-IMPORT-007 | Nothing to import: no file open, or the one open is no GSN Metamodel file |
| AF-IMPORT-008 | The imported case did not write, or did not read back strictly as the case made; names the save's code |
| AF-IMPORT-009 | The file chosen in the desktop's save dialog is the file imported, which the import never writes over |
| AF-IMPORT-010 | The file imported cites another by a relative `href`, and the desktop's save dialog chose another folder, from which it would name another file or none; names the first. The import rewrites no `href` |
