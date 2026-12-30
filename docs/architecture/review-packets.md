# Review packets

Milestone 4, step 3 of the [plan for review and agents](../roadmap/review-and-agents.md):
RA2, the core building a node's packet from the catalogue, and the packet
checks of RA4. SCCG reviews one element at a time, against its profile's
guidelines, with the data its profile names; what a reviewer was given
decides what a review can say, and "nothing found" is only meaningful
against it. The **review packet** is that data, built by the core the same
way every time. Each data package's carrier is a row of the mapping
record's "SCCG data packages" (V20 onwards), which is where a package with
no carrier, `not_implemented`, says so. The code cites these decisions by
their numbers.

| | Decision | Why |
|---|---|---|
| PK1 | **The packet** is built by `af-review` from the case's view, its document, the glossary, the evidence register, the review and the catalogue. It holds:<br>- the catalogue's `sccg_version` and `schema_version`;<br>- the node's SACM id, identifier and role, and for a confidence claim, an ACP's description (R17) too, each assurance claim point that shows it, with its relationship and the ends of its line (`acp_of`, V33, kept beside SCCG 0.12.0's `CONFIDENCE_OF` package until #1397's L2);<br>- the profile's id and name;<br>- `when_unavailable` and each availability state's meaning, verbatim;<br>- `review_pass_merge`, verbatim;<br>- `review_result`: SCCG's instruction for what a review returns, verbatim, and the four assessment codes with their meanings (`finding`, `no_finding`, `not_applicable`, `cannot_judge`), in every packet, a pass's too (#1397, L6a). A finding cites one guideline in the store and through `file_finding`'s `guideline` (L6b, FI16). Until assessments are kept per guideline (L6c), the tools, prompts, skill and pass reviewer say how they are recorded today: a finding per guideline; nothing found per pass, marked only when every guideline is `no_finding` or `not_applicable`; and a guideline that is `cannot_judge` said in the reviewer's answer, its pass left unmarked;<br>- the passes, each with its id, question, guideline ids and `review_pass_instruction` with the question filled in. A profile without passes is one pass with no instruction;<br>- each guideline of the profile whole, as published, `distinguish_from` and `tool` included; SU.1 among them for an Assumption, a Justification and a Context, as SCCG 0.12.0 publishes their profiles (CR15 of the challenge round, #1024; the application added it under 0.11.0, until [safety-case-core-guidelines#33](https://github.com/lasrod/safety-case-core-guidelines/issues/33) put it in the catalogue);<br>- the packages (PK2) and the pre-check results (PK4);<br>- the user's intent, if given.<br>It has no time and no sentence of the application's own. Its JSON is snake_case, as SCCG's names are | RA2. SCCG's tool contract, items 2, 4, 7, 10 and 11: the version, interpretations verbatim, packages under published names, `distinguish_from` in every pass, the instruction and the merge rule. Deterministic, so a test can hold it and two reviewers given the same case get the same packet |
| PK2 | **The packages**: every package in the profile's `required_data` and `optional_data`, in that order, each with its id, whether it is required, its state, and either its fields or, when `not_implemented`, a code saying why. Fields are SCCG's names and nothing else. Each direct context list follows the order of the nodes in the argument, even when their links occur in another order (#1788). The carriers are the mapping record's "SCCG data packages" rows (V20 onwards). Texts are read as the view draws them (T3) in the packet's language, which is the interface language. An element in a list is `element_id`, `element_type`, `text`, with the fields of its item type (contract 5.0.0): a `PARENT` element's `relationship_type` and `module`, a `STRATEGY` element's `strategy_context`, an `INHERITED_CONTEXT` element's `distance` and `through`, an `EVIDENCE_PATH` element's `module` in a case of modules, a `CONFIDENCE_OF` point's `relationship_type`, `from` and `to`, a proposal's `summary`; an away element, and a module or contract reference, carries `cites`, what it stands for (`child_element`, `path_element`). Where a required item field cannot be filled the package is `not_implemented` with a code, never `empty`: a parent the view draws no node for leaves `PARENT` `not_implemented` (AF-REVIEW-020). An away element is typed as the element it repeats and carries `away` beside them (`cites`, `module`, `module_name`), which SCCG names no field for ([SCCG issue #29](https://github.com/lasrod/safety-case-core-guidelines/issues/29); modular plan, M6). `element_id` is the SACM id, and `element_type` the `element_types` name of its role (V10 to V12), always a string: a node with no role is typed by the kind it is drawn as, a module or contract reference and a choice by their GSN names, and a node drawn neutral by what the file states it is, `Unknown` when it states nothing, or `Other` with `source_type` for a type SCCG has no name for (V40); a term with no definition has `""` (#1397, L2b). Every package of every packet of the samples and of SCCG's conformance cases is checked against SCCG's published payload schema in `af-review`'s tests, with `boon`, a dev-dependency only, so no build of the application holds it (D6) | SCCG: "a tool must send its data under these names; data under any other name is not seen". The SACM id is the one identifier a case cannot share between two nodes |
| PK3 | **The state** is SCCG's rule applied to what was built: `available` when every required field is present and at least one field is populated; `empty` when nothing is populated; `not_implemented` when the case has no carrier (the mapping record's rows), or when a required field could not be filled; `partial` when a list held more than the catalogue's `max_items` for it, cut there with its first items kept in the field's order, the package carrying `omitted` (how many each field left out) and the packet the catalogue's `when_partial`, verbatim, beside `when_unavailable` (#1397, L1). PROJECT_GLOSSARY is `partial` too, even with no term in it, when the case's glossary holds terms of more than 1,000 characters, which are not looked for in the texts (L3 of the [terminology plan](../roadmap/milestone-3-terminology.md)): `omitted` counts them, used by the node or not, so that no review takes a term for undefined; a term checked and not found does not count as omitted. SCCG contract 5 explicitly allows this for any supporting list, even without a published limit (#1788). When reading a snapshot for the current catalogue, Forge accepts omission counts only for lists, including the nested `other_evidence_ids` of SUPPORTED_CLAIMS. The packet dialog says "Partial: *n* left out" under each such field. `withheld` is never sent in milestone 4 | SCCG's `availability_states`; the C++ corrections |
| PK4 | **The pre-checks**: each of the catalogue's pre-checks whose `expected_data` holds the profile's selected-element package. Each has its id, guideline ids, `result_type`, `interpretation` verbatim, and its result: `candidate` (with the missing fields for `missing_fields` checks), `clear`, or `not_run` when an expected package is not implemented or `af-sccg` does not run the check (`prechecks::IMPLEMENTED`, which holds all eight of SCCG 0.17.0's): a check that did not run is never `clear`. They read SCCG's `fires_when` (V15 to V19, V36, V39), on the whole case, whatever a package's cut. An empty package is a fact about the case, so the check runs: a claim with no Strategy is what `check-explicit-strategy` looks for. They are the same checks the Problems panel lists, run for this node | SCCG's tool contract, items 3 and 4; the C++ `status: candidate, clear, not_run` |
| PK5 | **A node with several parents or strategies**: `PARENT` lists every parent (`parent_elements`, V21) and `STRATEGY` every strategy (`strategy_elements`, V25), each in argument order, as SCCG 0.12.0 publishes them (#1397, L1). `INHERITED_CONTEXT` walks every path up, each ancestor once from each parent, each item once with its `distance`, the fewest links up, and `through`, the parents whose ways up reach it, and at the top of a confidence argument, or above the node, from each assurance claim point's `from` end (V24; #1397, L2a); none chooses one of several. `AF-REVIEW-019`, which it sent before for several parents, is retired. Raised as [SCCG issue #28](https://github.com/lasrod/safety-case-core-guidelines/issues/28), which SCCG 0.12.0 answered | Decided by the user on 1 December 2026: report it as not implemented, and raise an issue with SCCG if it needs a change there. SCCG changed the three packages to lists in contract 4.0.0, and walks `INHERITED_CONTEXT` up every path |
| PK6 | **Shown and copied**: Element Properties' Review section has **Review packet…** for a node with a profile. It opens a dialog with:<br>- the node, the profile and the catalogue's version;<br>- the passes, each with its question, its guideline ids, the node's open findings in it and its mark (PK7);<br>- the packages, each with its name, required or optional, its state, and what it holds, or why it is not implemented;<br>- the pre-checks and their results;<br>- a **What to look at** field, which is the `USER_REVIEW_INTENT` package;<br>- **Copy as JSON**, which copies the packet exactly as the core built it, with the intent as typed;<br>- **Mark nothing found**, **Mark again** and **Remove mark** on each pass, as each pass's row in the Review section has them (FI7, #1305).<br>An away element in a package says what it repeats and in which module (modular plan, M6).<br>The labels are translated; the packet's content is the case's and the catalogue's, and is not.<br>Amended by DL18 of [milestone 5, step 2](agents-on-the-desktop.md): offered only in View ▸ Development mode | Decided by the user on 1 December 2026: see it and copy it. A user can hand a packet to their own agent today, and nothing leaves the application but by the user's paste. On 2 December 2026 the user put it behind Development mode: it confused people, and an agent reads it with `review_packet` |
| PK7 | **Nothing found** is recorded per pass: a mark holds the node, the pass (none for a profile without passes), who marked it, when, the SCCG version and the node as it was (FI1's `filedAgainst`). It is:<br>- stale when the node changes, by FI4's rule, or when its pass holds a guideline now that it did not in the catalogue the mark was made against (`PASS_HISTORY`; R1 of [the SCCG 0.12 plan](../roadmap/sccg-0.12.md)): a 0.11.0 mark on a claim's structure or sufficiency pass did not look for EV.10 or SU.7;<br>- refused while the node has an open finding in that pass;<br>- taken away by any finding open in that pass, whether filed, edited into it, reopened (by hand or with its proposal) or confirmed, the pass being the one that carries its guideline now, not the one it was filed in (#1853), and by a recorded challenge open again as its counter goal goes (#1854), which the edit answers: the core says which marks a change took away (`unmarked`) and the status says so;<br>- marked again against the node as it is now, from its row in the Review section or the packet's dialog, when stale;<br>- removed by the reviewer when wanted.<br>Element Properties lists each pass of the node as open findings (*n*), nothing found, nothing found but stale, or not reviewed. A change to marks is a change to the review (FI6): it changes the review's revision, not the case's, and is not in Undo | Decided by the user on 1 December 2026: per pass. SCCG's `review_pass_merge` says a pass not completed is not one that found nothing, so the pass is the grain at which "nothing found" is true |
| PK8 | **The recovery copy** keeps the marks | One rule for the whole review (PP11) |
| PK9 | **A finding filed from a packet** is checked against it in the core (RA4): the packet's node and the finding's are the same, each guideline is in the pass the finding names, and the packet's SCCG version is the catalogue's. The checks are `af-review`'s, ready for milestone 5; the interface files without a packet, as before (FI3) | RA4: a finding counts only in its own pass. Step 1 left these checks for when there are packets |
| PK10 | **A guideline assessed** (#1397, L6c; D3 of [the SCCG 0.12 plan](../roadmap/sccg-0.12.md)): the review holds one assessment per guideline of a node, with SCCG's codes. `finding` is never stored: it is an open finding of the guideline, filed while the node had the role it has now (#1924), and filing one takes the guideline's own assessment away. `no_finding`, `not_applicable` and `cannot_judge` are stored, with who, when, the SCCG version and the node as it was; `cannot_judge` names the packet's data package that stopped it, and a non-blank reason. Only supporting packages of the profile qualify, even when available. Reports from earlier versions retain their original state and optional reason (AF-REVIEW-069, 070). A nothing-found mark (PK7) is `no_finding` for each guideline of its pass not assessed otherwise. A pass is completed when each of its guidelines is assessed, and clean when completed with none `finding` or `cannot_judge` (`Review::coverage`). An assessment is stale when its node changes, as a mark is. Once a pass is assessed whole again, what was filed of the node as it was goes: a stale mark and stale assessments of the pass (`Review::drop_superseded`). Removing a pass's result removes its mark, or, where it has none, its assessments. A node with a `cannot_judge` counts as checked (RP2), so a review request holding it finishes (RP10) | SCCG 0.12's `review_result`: a guideline that could not be judged is not one with nothing found. Decided by the user, D3 |

## Packets across passes (#1788)

The reviewer receives the catalogue's profile rationales and result instruction.
A claim's packet, the largest, carries only the rationales of `SIBLING_CLAIMS`
and `PARENT`, which say how to use them: a case a sibling covers is no gap in
the claim. The others only say which guideline needs which package.

A whole packet of more than 64,000 bytes is not sent to an agent when its
profile has passes: AF-MCP-052 names the passes, to be asked for one at a time
(`af_agent::PACKET_BYTES_MAX`). A single pass, and a packet of a profile without
passes, may be larger, as nothing smaller can be asked for, up to the limit of any
answer (MF30, AF-MCP-055). The 64,000 bytes are for what an agent is given; the
packet dialog shows every packet whole. `review_packets` gives the packets of
several nodes within the same 64,000 bytes, what they share said once (MF29, #1924).

A packet whose selected element is unavailable reports `not_performed` with a
reason and no passes. For each performed review the first successful MCP filing
records the state of every required and optional profile package, including
positive omission counts for partial data. The Checked view and the Markdown export
show the supplied data separately from individual assessments.

Each filing checks the packet reference against the profile packages rebuilt
from the case. A changed packet requires a fresh reference and starts a
separate snapshot, even if the same packages are still available. Pass
questions, the extra user intent outside the profile and `CHANGE_HISTORY` are
excluded from the digest. The history changes while a node is reviewed, by the
agent's own proposal, its word that a finding no longer applies, another
session's finding or the user's typing in an open proposal, and none of these
refuses a filing. The packet reference carries the state of the history sent
with it, and the snapshot records that; one whose history is not of a packet
sent since the case or its review was opened is refused (AF-MCP-011). The passes alone (`passes_only`) hold
no data, so they come without a reference and nothing is filed from them. A
finding filed before SCCG moved its guideline to another pass is cited, and
keeps its pass from being marked, in the pass that carries the guideline now. A
changed packet does not make the marks of the node's other passes stale: that
is PK7's rule, of the node alone. Older reports without snapshots stay
that way.

Each recorded snapshot has a number, and each mark and assessment an agent files
keeps the number of its packet (`packet`, #1834). A node whose results that count
come from packets with different digests is shown as judged on different data, in
the Checked view and the Markdown export and as `different_data` in `review`, and
each recorded packet is listed with the passes judged from it. Packets that
differ in `CHANGE_HISTORY` alone are the same data, listed apart only where its
availability differs. Nothing
goes stale by it. A guideline counts by the filing that says how it stands: its
own assessment, or else the mark of its pass. A person's mark names no packet and
makes no difference, and neither does an open finding, which stays from review to
review. A challenge marked as having found nothing is no pass, and names no
packet. A report whose mark or assessment names a packet it does not hold for that
node and SCCG version, or one no review was made from, is refused.

| Code | When |
|---|---|
| AF-REVIEW-019 | Retired: `INHERITED_CONTEXT` walks every path (PK5); no longer sent |
| AF-REVIEW-020 | Not implemented: the case has no carrier for the package (PK2) |
| AF-REVIEW-021 | No packet: the node has no profile (V14); for a resolved away element, the element it repeats follows, reviewed in its own module (modular plan, M6) |
| AF-REVIEW-022 | Nothing found refused: the pass has an open finding on the node (PK7) |
| AF-REVIEW-023 | No such mark (PK7) |
| AF-REVIEW-024 | Filed from a packet: the finding's node is not the packet's (PK9) |
| AF-REVIEW-025 | Filed from a packet: a guideline is not in the pass named (PK9) |
| AF-REVIEW-026 | Filed from a packet: the packet is of another SCCG version (PK9) |
| AF-REVIEW-027 | Nothing found: a pass the node's profile does not have, or none named where it has passes (PK7); a packet for a pass the profile does not have (MF19) |

Left out on purpose: sending a packet to a model (RA1: only the user's own
agent, over MCP, in milestone 5; copying is the user's own act); merging
findings from several passes, and a review "incomplete" when a pass did not
run (milestone 5); `withheld` (nothing to withhold until an agent reads the
case); a carrier for `EVIDENCE_BASIS`, `STANDARD_LINKS`, an element's
`status`, `tags` or `notes`, or evidence's `artifact_type` or
`cited_section` (none is decided in the mapping record); and a packet for a
line, an ACP or a node with no profile (V14).

The C++ application's `PrepareSccgReview` (`cpp` branch,
`src/review/sccg/`) built one request per pass. Four of its corrections set
the rules here: a missing package fell through to `not_implemented`, so a
top goal's absent parent read as a gap in the tool when it is a fact about
the case (`empty`); packages were sent under names the catalogue does not
publish, and so read as empty; a package with a required field missing
counted as available; and a workaround sent `EVIDENCE_BASIS` available with
every field empty. The lesson is SCCG's own: build every package under its
published names, and let the rule decide its state.
