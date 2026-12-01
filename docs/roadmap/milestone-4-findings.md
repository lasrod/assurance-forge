# Milestone 4, step 1: findings

**Authority: plan.** This page says what a review finding is, how a person
files one against a node and deals with it, where findings are shown, and how
they are kept from being lost before review reports can save them. It is
short-lived: when the last goal is done, what it decided is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

It is the first step of milestone 4 in the
[plan for review and agents](review-and-agents.md), whose decisions RA1 to
RA18 it builds on: a finding names one node and cites guidelines (RA3), every
finding filed is checked (RA4), findings live in the session (RA6), and manual
review comes first (RA7).

## The outcome

A person reviewing a case files **findings**. A finding names one node, cites
one or more guidelines of that node's SCCG review profile, says what is wrong
and, if the reviewer wants, how to repair it. It is open until someone
resolves it, and a finding whose node has changed since it was filed is shown
as **stale**, with the text it was filed against.

The selected node's section in Element Properties becomes a **Review**
section: its open findings and its pre-check candidates first, its role and
profile on one line, and **File finding…**, whose guideline picker offers the
profile's guidelines by pass. The long list of the profile's guidelines leaves
Element Properties; the profile line opens them in the Guidelines tab. A new
**Review** tab of the bottom dock lists every finding of the case. Open
findings are also warnings in the Problems list, under a **Review** source,
so they mark their nodes on the diagram as other warnings do.

Findings are not part of the SACM file. Until step 4 saves them in a review
report, closing a file that has findings asks first, and the recovery copy
carries them, so a crash does not lose them.

### Done when

1. A finding can be filed on any node that has an SCCG profile, citing one or
   more of that profile's guidelines (from one pass, where the profile has
   passes), with a problem text and
   an optional repair, from Element Properties, from a pre-check candidate,
   and from a guideline in the Guidelines tab.
2. A finding that does not pass the checks of RA4 is refused with a code: an
   unknown node, a node with no profile, an unknown or retired guideline (a
   retired one naming what replaced it), a guideline outside the node's
   profile, guidelines of more than one pass of a profile that has passes,
   no guideline, no problem text.
3. A finding can be edited, resolved with an optional note, reopened, and
   removed. A finding whose node's text or role has changed is shown stale
   with the text it was filed against, until the reviewer resolves it or says
   it still applies; one whose node is gone is listed apart. Undo of the
   change brings it back to current. A stale or orphaned finding's texts can
   still be edited.
4. The Review tab lists every finding with its node, guidelines, problem,
   status and who filed it; resolved findings are hidden unless asked for;
   choosing one selects its node.
5. Open findings are warnings in the Problems list under a Review source,
   marked on the diagram and filtered like any other source.
6. Element Properties shows the selected node's Review section in place of
   the profile's full guideline list.
7. Closing the file, opening another or quitting with findings asks first;
   the recovery copy carries the findings, also when the document has no
   unsaved changes, and restoring it brings them back.
8. It works in the desktop and the web application, in English and
   Japanese, with browser tests in Chromium, Firefox and WebKit.

### Out of scope

| Left out | Why |
|---|---|
| Proposed changes attached to a finding | Step 2 (RA5) |
| A node's review packet, and marking a node reviewed with nothing found | Step 3: "nothing found" is only meaningful against what the reviewer was given, which the packet records (SCCG: an empty finding list means the checks that ran found nothing) |
| Saving findings, and opening a saved review | Step 4, the review report (RA6) |
| Findings filed by an agent, the self-review flag, the packet checks of RA4 | Milestone 5. A person filing by hand has no packet, and whether a person wrote the node they review is not known to the application |
| A severity or priority | SCCG publishes none and a model's was meaningless (RA3). Findings are ordered by node, guideline or date |
| Findings on a relationship, an ACP, or several nodes at once | SCCG reviews one selected element per profile; a line or an ACP has no profile |
| Dismissing a finding as not applicable | Decided by the user on 30 November 2026: open, then resolved, with a note. A finding filed by mistake is removed |

## What the C++ application did

Its review items (AF-METH-003, on the `cpp` branch in
`src/core/reviews/review_item.h`) had an element, a title, a message, a
severity, a reviewer name, guideline ids, a source (manual or AI), open or
resolved with an "applied" note, and created and updated times. They were
kept in a side file of the project, a second model the Rust rebuild does not
repeat (RA6). It also kept a per-element review state (reviewed by a person,
reviewed by AI, failed), which is left to step 3 here. Its guideline picker
listed ids only. What it lacked, and this step adds: a check that the
guidelines are the node's, the pass, the catalogue's version, and a finding
going stale when its node changes.

## Decisions

| | Decision | Why |
|---|---|---|
| FI1 | A finding holds: an id the review gives (`F1`, `F2`, …, one more than the highest id the review has held, so never reused, also after a restore); the node's element id; the guideline ids, one or more, in the profile's order; the pass they are in, where the profile has passes; the problem (required) and the repair (optional), as written; who filed it; when it was filed and last edited, by the frontend's clock, given with each call (the core has none, as R2 says); the SCCG version; and the node at filing: its role, its identifier, and its statement in each language. Its status is open, or resolved with when, by whom and an optional note | RA3. SCCG's guideline examples pair a problem with a repair, and `tool.repair` is a repair offered, not applied. The version is what SCCG asks a finding to carry (`tool-integration.md`, rule 2). No title: the problem's first line is what a list shows |
| FI2 | The pass is not chosen: it is the one that carries the cited guidelines, since the passes partition the profile (SG2). Guidelines of two passes are refused; the picker greys out the other passes once one guideline is chosen. In SCCG 0.10.0 and 0.11.0 only `claim_review` has passes (four, over 33 guidelines); a finding under any other profile has no pass, and its picker is one list | SCCG's `review_pass_merge`: a finding counts only in the pass that carries its guideline. A person filing by hand gives the same record an agent's pass will. Passes are optional in the catalogue, and `af-sccg` accepts a profile without them |
| FI3 | Filing is checked in the core by RA4's checks for a person: the node exists and has a role and profile (SG3); each guideline is published, and a retired one is refused naming its replacements; each is in the node's profile; where the profile has passes, all are in one; there is at least one; the problem is not blank. Each refusal is a code, `AF-REVIEW-001` to `AF-REVIEW-008` (below). An edit is checked for what it changes: new guidelines against the node as it is now, so they cannot be changed on an orphaned finding; the texts alone are always accepted, so a stale or orphaned finding's words can be corrected | RA4; the core sends codes (CLAUDE.md). Unknown fields matter at the MCP boundary (milestone 5); the interface's calls are typed |
| FI4 | A finding is **stale** when its node's role, identifier or statement in any language differs from what it was filed against, or when the catalogue built in no longer publishes a guideline it cites (a finding restored from a copy another build wrote), naming the replacement of a retired one, or places it outside the node's profile or in another pass; **orphaned** when its node is not in the case. Both are worked out at each revision, not stored, so undoing the change makes the finding current again. **Still applies** takes the node as it is now; resolving a stale finding is allowed | RA3: the text it was filed against is what a reader needs to judge it. Derived, as the problem list is, so undo cannot leave a wrong mark |
| FI5 | Who filed it: the reviewer's name, set in the Review tab and kept per user as the problem filters are (PL8), or no name. The application asks nobody to sign in | A report names its reviewers (RA6). The application has no accounts, and a name is what the C++ items carried |
| FI6 | Findings live in `af-review`, a pure crate, held by the core beside the open document and dropped with it. A change to the findings is not a document change: it does not change the revision, is not undone by Undo, and does not make the document unsaved. The review has a revision of its own; the problem list is derived again when either changes | One model: the argument is the SACM document, and findings are about it, not part of it (RA6). An agent filing a finding in milestone 5 must not make the person's edit in progress out of date. Undo is the argument's history |
| FI7 | **Element Properties' Review section**, in place of the profile's guideline list: the role and profile on one line (`Claim · claim_review, 33 guidelines ›`, opening them in the Guidelines tab); the node's open and stale findings; its pre-check candidates, each with **File as finding**; and **File finding…**. A node with no profile says so, as it does now | Decided by the user on 30 November 2026: the list of 33 guidelines was too much to show on every selection, and guidelines are what a finding cites |
| FI8 | **Filing**: a dialog with the node named at the top, a guideline picker (the profile's guidelines grouped by pass, each with its id, title and `short_rule`, filtered by typing an id or a word), the problem and repair texts, and **File**. Choosing one guideline offers its published repair statements to copy into the repair text. **File as finding** on a candidate opens it with the candidate's guideline chosen and its words as the problem. The Guidelines tab's detail gains **File finding on {node}** when the selected node's profile has that guideline | One way to file, reached from where a reviewer is looking; SCCG: offer the repair, do not apply it |
| FI9 | The **Review tab**, in the bottom dock: the findings as a list grouped by node in the argument's order, or by guideline; each row has its status, node identifier, guideline ids, the problem's first line, who filed it, and a stale or orphaned tag. Toggles show resolved and orphaned findings (off by default) with counts. Choosing a row selects its node; the detail beside it (or below, in a narrow dock, as the Glossary does) shows the whole finding, the text it was filed against when stale, and Edit, Resolve or Reopen, Still applies, and Remove (which asks). The reviewer's name is set in the tab's toolbar | Decided by the user on 30 November 2026. The Glossary and Guidelines tabs' pattern (M4, SG4) |
| FI10 | **Problems**: each open finding is a warning, `AF-REVIEW-101` (`AF-REVIEW-102` when stale), in a **Review** source, naming its node, with its guideline ids as the requirement and its problem's first line as an argument. Resolved and orphaned findings are not problems. Choosing one shows **Open in Review**. Marks and filters treat the source as any other (PL4, PL8). The source is an exception to PL7: its problems come from the review, not the file, and go when a finding is resolved; the same file with the same review gives the same list, and it does not depend on the interface language (PL12) | Decided by the user on 30 November 2026. A finding's text is the reviewer's, carried as data as a node's name is; the code is what is translated |
| FI11 | **Losing findings**: closing the file, opening another, or quitting while findings exist asks first ("This review has *n* findings, which are not saved with the case"), before the unsaved changes question if there are both; the web page's `beforeunload` asks as it does for unsaved changes. Step 4 adds Save Review… to that question | Decided by the user on 30 November 2026. Amended by RR8 of step 4 ("Review reports" in [`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-reports)): it follows whether the review has changes not saved to a report |
| FI12 | **The recovery copy carries the findings**: the envelope's version 2 adds the review (R1). It amends three rules of the recovery copy. R2: the page asks for a copy about one second after a change to the document *or* to the review, and a copy asked for at a document or review revision no longer current is not made. R3: a copy is kept while the document has unsaved changes *or* the review has findings, and removed when neither holds. R6: a copy whose review has findings is offered even when its document holds what the file holds. Version 1 copies are still read; a version 2 copy is set aside by an earlier build, as R7 says. Restoring brings the findings back beside the document; as FI6 says they are not in Undo's history, so undoing the `Restore` returns the document to the file's text and leaves the findings, which are then stale against it, as they are. A copy whose document holds what the file holds restores the findings alone, with no command to undo. Restored findings are not checked again on the way in: they are shown as filed, stale where FI4 says | Decided by the user on 30 November 2026. One copy, one restore, the same rules as the document's otherwise. A finding records the text it was filed against, so showing it stale after an undo tells the truth about it. Amended by RR8 of step 4 ("Review reports" in [`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md#review-reports)): it follows whether the review has changes not saved to a report |
| FI13 | The finding texts are kept as written, in the language the reviewer wrote them, and are not translated. The review tab's labels are | As glossary definitions are kept |

### The codes (FI3, FI10)

| Code | When |
|---|---|
| AF-REVIEW-001 | No node with this id in the case |
| AF-REVIEW-002 | The node has no SCCG profile (SG3): a neutral node, or one of another package drawn here |
| AF-REVIEW-003 | A guideline id the catalogue does not publish |
| AF-REVIEW-004 | A retired guideline; its replacements are given as arguments |
| AF-REVIEW-005 | A guideline not in the node's profile |
| AF-REVIEW-006 | Guidelines of more than one pass, in a profile that has passes |
| AF-REVIEW-007 | No guideline |
| AF-REVIEW-008 | The problem is blank |
| AF-REVIEW-009 | No finding with this id (edit, resolve, reopen, remove) |
| AF-REVIEW-010 | Nothing is open to review, or the catalogue built in is not there |
| AF-REVIEW-011 | The frontend's own: a review call the shell or the core did not answer |
| AF-REVIEW-101 | Problem list: an open finding on a node |
| AF-REVIEW-102 | Problem list: an open finding whose node has changed since it was filed |

## The pieces

| Piece | Where |
|---|---|
| The finding, its checks, staleness, the review's revision | `crates/af-review` (new; depends on `af-sccg`, `af-gsn`, `sacm`) |
| The review held beside the document, the Review problem source, the recovery envelope's version 2 | `af-api`, `af-problems` |
| `review`, `fileFinding`, `editFinding`, `resolveFinding`, `reopenFinding`, `confirmFinding`, `removeFinding` | `af-api`, both shells, the TypeScript bindings |
| The Review tab, the filing dialog, the Review section of Element Properties, the closing question | `ui/` |

## The goals

- [x] **G1.** `af-review` (FI1 to FI4, FI6): the finding, filing and editing
      with every refusal tested (each code made to fire and made not to),
      a finding under a profile with passes and one without, an edit of the
      texts of a stale and of an orphaned finding,
      resolve, reopen, still applies, remove, staleness and orphaning from a
      document and its view, including undo bringing a finding back.
- [x] **G2.** The core and the shells (FI6, FI10, FI12): the review in
      `af-api` with its revision, the Review problem source, the recovery
      envelope's version 2 read and written (and version 1 still read), a
      copy kept for findings alone and offered, a restore then undone, a
      restore followed by filing (no id reused), the
      wasm and desktop calls, the bindings.
- [x] **G3.** Filing and Element Properties (FI7, FI8, FI13): the Review
      section, the filing dialog and its picker, File as finding, File
      finding on {node} in the Guidelines tab; browser tests in both languages.
- [x] **G4.** The Review tab and keeping findings (FI5, FI9, FI11): the tab, its
      toggles and detail, the reviewer's name, the closing question in both
      shells, the page asking for a copy after a change to the review (R2 as
      FI12 amends it), a recovery copy restored with its findings; browser tests, and
      the desktop driven as an e2e run where the session allows.
