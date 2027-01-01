# Statements written as GSN asks

**Authority: plan, decided.** Written on 5 December 2026. The user decided
ST1 on its own on 5 December 2026, and accepted ST2 and ST3 as a set the same
day. It answers where a check that statements follow GSN v3
§1:2.3 belongs: in the core, in review, or nowhere. Each decision says who settled it: **the standard** (cited), or **decided by the user** (on its own, or with the other decisions of 5 December 2026 accepted as a set).

## What the standard says

GSN v3 §1:2.3, "The Language of Goal Structures", read on 5 December 2026:

| Element | Rule |
|---|---|
| Goal | "A single goal statement, expressed as a proposition in the form of a noun-phrase + verb-phrase sentence" (§1:2.3.2) |
| Strategy | "A brief description of the argument approach" (§1:2.3.3) |
| Solution | "Make no claim … They shall therefore be stated as noun-phrases" (§1:2.3.4) |
| Context | A reference to an artefact "shall be expressed as a noun-phrase"; explanatory information "stated briefly using complete sentences of a noun-phrase + verb-phrase structure" (§1:2.3.5) |
| Assumption, Justification | "Stated as fully as necessary, using complete sentences in the form noun phrase + verb phrase" (§1:2.3.6) |
| Counter goal, counter evidence | A goal "expressed to make a claim that asserts a challenge"; statements such that "the crux of the challenge is unequivocally communicated" (§1:6.4.2 to §1:6.4.4) |

These are rules of grammar and meaning, in whatever language the case is
written. Nothing in the file's structure says whether they hold.

## What is built

- **No check** in the problem list (GSN3-CORE-011 was absent in the C++
  application too).
- **SCCG's guidelines cite §1:2.3** (`external/safety-case-core-guidelines`,
  `content/guidelines`): CL.1 "Write each claim as a falsifiable
  proposition" and CL.2 "Put one main claim in one goal" (§1:2.3.2); CL.3 and
  CL.6 (§1:2.3.2 to 1:2.3.3); AR.2 "State the inference step explicitly"
  (§1:2.3.3); EV.3 (§1:2.3.4); AR.6 (§1:2.3.5); AR.8 (§1:2.3.6); AR.1 and
  RD.1 (§1:2.3.2 to 1:2.3.6). CL.1 also applies to a GSN counter claim. They
  reach a reviewer, person or agent, through each node's review packet
  (`af-sccg`, `af-review`).
- **SCCG's pre-checks** are the deterministic part (`af-sccg`, `prechecks`,
  V15 to V19 of the mapping record). None covers §1:2.3; CL.1 publishes
  markers (`requirement_phrasing`: "shall", "must", "is required to", "needs
  to") and a suggested check, `check-claim-is-proposition`, but no
  pre-check with a `fires_when`.

## Decisions

| | Question | Options | Recommended | Who | Why |
|---|---|---|---|---|---|
| ST1 | **Where the check belongs** | (a) **the core**: a GSN check in the problem list; (b) **review**: SCCG's guidelines in each node's review packet, as now, with any part of §1:2.3 no guideline covers raised with SCCG; (c) review, and a deterministic SCCG pre-check once SCCG publishes one for CL.1; (d) nowhere | (c): (b) now, a pre-check when SCCG has one; decided | **Decided by the user on 5 December 2026** (Q-ST1) | A proposition, a noun phrase and "one claim" are judged by reading, in any language: a check in the core would guess, and the problem list lists what is wrong, not what might be. Review is where judgement is, and SCCG already cites every clause of §1:2.3. A pre-check is a candidate, listed as information, and its rule is SCCG's (V15 to V19: "no word list of our own"), so it is defined there first |
| ST2 | **What the coverage inventory says** | GSN3-CORE-011's row: "Nothing to build in the core; covered by SCCG review" and this page | As listed, now that ST1 is decided | **Decided by the user on 5 December 2026 (accepted as a set)** | The inventory says where each construct is met |
| ST3 | **An SCCG issue** | Ask SCCG for a pre-check of CL.1 (its markers already exist), and check that §1:6.4's dialectic rules are covered for counter evidence, which CL.1 does not name | As listed | **Decided by the user on 5 December 2026 (accepted as a set)** | The guidelines are maintained in their own repository; Assurance Forge builds what they publish |

### Decided by the user

**Q-ST1. Where should "statements written as GSN asks" (§1:2.3) be checked?**
Decided on 5 December 2026: **(c)**.

- (a) In the core, as a GSN check in the problem list.
- (b) In review only, through SCCG's guidelines, as now.
- (c) **Recommended.** In review, plus a deterministic SCCG pre-check once
  SCCG publishes one (CL.1's "shall" and "must" markers are a start).
- (d) Nowhere.

## The goals

- [x] **SS-1.** The SCCG issue (ST3), filed on 24 December 2026 as
      [SCCG #65](https://github.com/lasrod/safety-case-core-guidelines/issues/65); the inventory's row (ST2).
- [x] **SS-2.** The pre-check in `af-sccg`: SCCG 0.16.0 publishes two of CL.1,
      one for a claim and one for a challenge, built as V39 (#1179).
