# Concise agents: before and after

Issues [#1031](https://github.com/lasrod/assurance-forge/issues/1031) and
[#1033](https://github.com/lasrod/assurance-forge/issues/1033). An agent
building, revising or reviewing a case wrote too much. It put the work products
into the nodes, and its findings restated the guidelines. This page gives the
guidance it now follows, and examples written by hand to show the difference.
No model was run to produce them.

## The guidance

The guidance is one text in `af-agent` (ARCHITECTURE.md, MF25). Each part is
defined once and given where an agent writes:

| Where | What it gets |
|---|---|
| The server's instructions | All of it |
| `build_case`, `propose` | The part on nodes (`WRITING_NODES`) |
| `review_node`, `review_case`, `challenge_node`, `challenge_request`, `file_finding` | The part on findings (`WRITING_FINDINGS`) |
| `review_packet`, the reviewer and challenger agents, the review skill | A pointer to `file_finding` |

Its words, as [the MCP reference](../reference/mcp.md) prints them:

- Put the main point first in what you write, and leave out what the reader
  does not need.
- Write the case at the level of the argument. A goal is one claim; a strategy
  is one line. A Solution names its work product and gives its location: a
  file's path, or a URL or section anchor. Detail that describes the work
  product lives there, not in the node: counts, file lists, requirement ids
  and mechanisms. A count or id that limits or qualifies the claim stays in
  the node, as a known failure does. Answer a finding that asks for detail by
  improving the work product, or with a context node; do not grow the node.
- Write a finding's main point first, briefly, then why it matters. Cite an
  SCCG guideline by its id; do not restate its text.
- Brevity never drops scope, assumptions, qualifications or evidence
  references. Name missing support.

EV.4's pre-check now takes a precise location as precise: a fragment
(`report.pdf#page=12`), or the path of one source, test or data file inside a
folder (`crates/sacm/tests/serde.rs`). It no longer pushes a Solution to carry
the detail its file gives (mapping record, V17). A document's path alone still
cites the whole report, and so does an archive's or a repository's.

## 1. A finding

**Before**

> Problem: The Solution Sn3 references the "Brake validation report" as the
> evidence supporting goal G4, which claims that the emergency braking function
> stops the vehicle within the required distance. SCCG guideline EV.4 states
> that one should "reference the exact section, figure, table, dataset, or
> artifact portion that supports the claim when practical", and its rationale
> explains that broad references to whole reports create the illusion of
> support without making the evidential link easy to review. In this case the
> report is cited as a whole, which means a reviewer would have to search
> through the entire document to find the relevant results, and it is not clear
> which test campaign, which scenarios or which table contains the stopping
> distance measurements that are relied upon.
>
> Repair: Update Sn3 so that it references the specific section, table or
> figure of the brake validation report that contains the stopping distance
> results, for example by adding the section number and table number to the
> statement of the Solution, so that a reviewer can find the support quickly.

**After**

> Problem: Sn3 cites the whole brake validation report. A reviewer cannot find
> the stopping-distance results quickly (EV.4).
>
> Repair: Locate the section that shows them, as
> `reports/vr-04.pdf#section-6.3`.

The main point comes first. The guideline is cited by id, not quoted. The
repair puts the detail in the location, not in the statement.

## 2. An authored node

The libSACM Solution quoted in #1033.

**Before**

> W3C XML Conformance Test Suite 20130923 in CI: each of the 1,017 selected
> not-well-formed cases of XML 1.0 (fifth edition) and Namespaces 1.0 is
> refused without a panic; 484 are excluded by name: 309 for earlier editions
> only, 172 for XML 1.1 or Namespaces 1.1, and 3 Namespaces 1.0 cases, each
> with its reason (LIB-SEC-006, crates/sacm/tests/w3c_xml_conformance.rs).
> Hostile input that ends in a refusal, for G6.

**After**

> W3C XML conformance tests: every selected not-well-formed case is refused
> without a panic.

- Location (`setEvidenceLocation`): `crates/sacm/tests/w3c_xml_conformance.rs`
- Version (`setEvidenceArtifact`): the release tag the case is made for

The counts, the exclusions and their reasons stay in the test file, and so
does the requirement id LIB-SEC-006. They describe the work product. The word
"selected" stays in the node, because it bounds the claim; which cases are
selected is the file's to say. A reader who needs them goes there. "For
G6" is the line from the Solution to G6. "Hostile input that ends in a refusal"
says why it supports G6, so it belongs to G6 or its strategy. EV.4 no longer
fires on this Solution: its location is the path of a test file inside a
folder.

## 3. A revision that answers a finding

Finding F7 on the Solution above: "State the selection: which cases are run
and which are excluded."

**Before**: the agent grows the node. It proposes a new statement that adds
"1,017 selected … 484 are excluded by name: 309 …, 172 …, and 3 …". The
finding is closed, and the node becomes the one in example 2.

**After**: the agent answers in the work product. The selection is the test
file's, and the reasons for each exclusion are in it. The agent tells the user
that, and proposes one of these:

- If the selection is documented in a section of an evidence index, it locates
  the Solution there:
  `setEvidenceLocation` to `docs/security/evidence.md#w3c-conformance`.
  Why: "Answers F7: the selection and its exclusions are in the evidence
  index's W3C section, which the Solution now locates."
- If a reader needs the selection to read the claim, it adds a context node to
  the goal: "Selected cases: the not-well-formed cases of XML 1.0, fifth
  edition, and Namespaces 1.0." Why: "Answers F7: the scope the claim is read
  in."

If the work product does not say it yet, the agent says that the file needs it.
It does not put the detail in the node instead.

## 4. A case where more detail is necessary

Brevity never drops a qualification. A Solution for a test campaign that has
failures:

**Too brief**

> Brake test campaign BT-7: the scenarios pass.

**Right**

> Brake test campaign BT-7: 412 of 415 scenarios pass; the 3 failures are open
> (ISS-88).

The counts and the issue id stay, because they limit the support. The
guidance says so: a count or id that limits or qualifies the claim stays in
the node. RD.3 says a
known limitation stays visible where the claim is read. Without them, the node
claims more than the evidence shows. This differs from example 2: those numbers
described the work product, and these qualify the claim.

The same holds for a finding. A doubt that rests on a counter-result names it
and its location ("BT-7's scenario S14 fails on wet asphalt, table 9"), because
the user needs the reference to judge the doubt.

## 5. A general answer

The user asks: "What did the review find on G6?"

**Before**

> I have completed the review of goal G6 against the Safety Case Core
> Guidelines. The review packet for G6 contained four passes, which I worked
> through one at a time. In the first pass, which concerns the clarity of the
> claim, I found that the claim covers three different topics, which goes
> against guideline CL.3, "Avoid the essay-in-the-box", which says to keep
> claim text short… In the second pass… The third and fourth passes found
> nothing.

**After**

> Two findings on G6, both open:
>
> - F3 (CL.3): the claim lists three topics.
> - F4 (EV.1): its third sub-claim has no evidence.
>
> The other two passes found nothing.

## The check against over-detail

#1033 also asks for a review guideline against over-detail. SCCG does not have
one yet. It was asked upstream in
[lasrod/safety-case-core-guidelines#32](https://github.com/lasrod/safety-case-core-guidelines/issues/32).

Assurance Forge has no pre-check of its own for it. Its checks read their word
lists and thresholds from SCCG's catalogue (mapping record, V17), so it waits
for SCCG to publish one. One candidate rule was measured: a node's statement
fires when it holds at least two of these:

- two or more requirement-style ids;
- a file path;
- four or more numbers.

| Corpus | Statements | Fired |
|---|---|---|
| `testdata/` samples | 1,267 | 0 |
| libSACM security case, before its revision | 52 | 6, all over-detailed Solutions |
| the Solution in example 2 | 1 | 1 |

## Still to do

- The Review tab shows each finding's summary first, with its detail on
  demand (#1031). It is designed, not built.
