# What the security case takes from Common Criteria

The [security case](../assurance/security-1-0.sacm) has goals with words such as
"appropriate". This page says, for each part of the case, what the measure is, where
it comes from, and what is not met (#1913).

**Assurance Forge is not certified, and does not claim to conform to Common Criteria
or to any of its assurance levels.** The project uses some of its requirements as
questions to ask itself. When the release may ship is decided as before, in
[Security for 1.0](../roadmap/security-1-0.md).

This is an AI agent's proposal of 30 December 2026. The maintainer has not yet
judged it.

## The texts used

- CC:2022, Release 1, November 2022: [Part 2](https://www.commoncriteriaportal.org/files/ccfiles/CC2022PART2R1.pdf)
  (what a product does) and [Part 3](https://www.commoncriteriaportal.org/files/ccfiles/CC2022PART3R1.pdf)
  (how one can be sure of it).
- [CEM:2022](https://www.commoncriteriaportal.org/files/ccfiles/CEM2022R1.pdf), Release 1: how an evaluator works.
- [Errata and Interpretation](https://www.commoncriteriaportal.org/files/ccfiles/CCMB-2025-001-v1_2-Errata_Interpretation_CC_CEM_2022.pdf),
  version 1.2, 15 October 2025. None changes what is taken here from ASE_SPD.1,
  ADV_ARC.1 or ATE_COV.2. For ALC_DEL.1 it says "recipient" for "consumer".

## What is assessed

| In | Out |
|---|---|
| The desktop application on Windows, macOS and Linux | The user's agent and the model it uses |
| The web application, in the browser | The browser, the system's webview and the operating system |
| af-mcp, on a file and connected to an application | Permissions the user gives an agent elsewhere |

The version is 1.0. Until it is made, the case describes `main`.

## One example

G1.1, on the architecture:

- **Before:** "The software architecture applies appropriate security principles."
  Which are appropriate was the project's own list, with no reason for it.
- **After:** "The architecture keeps to the security rules set for it, and its
  boundaries and threats are documented." The rules are named as the project's own.
  Two are tied to ADV_ARC.1, which asks that a product keeps its parts separate,
  protects itself, and leaves no way around its controls. That the last is not shown
  as a whole is a challenge to the goal, Ch19.

The standard gives the measure. The evidence is still the project's own: that the
core builds where there are no files and no network, and that its code has no
unsafe part.

## Rules that are the project's own

These are stricter than, or outside, what the standards ask, and stay as they are:

- **Only a person accepts a change** (RA10). FDP_ACC.1 asks that there is a rule for
  who may do what. It does not say that the rule must be this one.
- **No AI provider and no key in the application** (RA1).
- **No connection beyond the user's computer** by the desktop application or af-mcp.
- **No code from outside the project** (26 December 2026).

## Part by part

| Part | Measure | From Common Criteria | Decision | Not met or not shown |
|---|---|---|---|---|
| The claim, G1, G1.9 | Each threat is answered or accepted | ASE_INT.1, ASE_SPD.1, ASE_OBJ.2: scope, threats, objectives | Used in part: [the trace](threat-trace.md). There is no formal Security Target | 25 threats have a gap. No person has judged the trace |
| G1.10 | [ASVS 5.0 Level 2](asvs-5-l2.md) | None | ASVS fits better | 12 requirements accepted in writing |
| Architecture, G1.1 | The project's four rules | ADV_ARC.1: separate parts, self-protection, no way around | Used in part, to choose and explain the rules | That no control can be gone around is not shown as a whole (Ch19). G1.1.3.7 is one known place |
| User data, G1.2 | The threats at each boundary, and ASVS | None needed | The threats are more exact | No evidence yet: G1.2.15, G1.2.16, G1.2.18, G1.2.27. Shown in part: the goals with an open challenge, which [the trace](threat-trace.md) names |
| Agents, G1.3 | What the user allowed: [the permissions](releases/1.0.md) | FDP_ACC.1 and FDP_ACF.1: who may do what to what, by which rule. ADV_FSP.2: every way in is described | The table of permissions is that policy. The tools' [reference](../reference/mcp.md) describes the ways in | Not compared interface by interface. A client's name is not proved (Ch5). A refusal by the protocol library can be larger than the 1 MiB that G1.3.25 states (Ch40, #1978) |
| Accountability, G1.4 | Only a person accepts | FDP_ACC.1, as above | The rule is the project's own | [The review of its evidence](evidence-review.md) |
| Development, G1.5 | ASVS and [NIST SSDF 1.1](owasp.md#nist-ssdf-sp-800-218-by-practice) | ALC, in part | SSDF fits better: it is written for making software | G1.5.6, G1.5.9 |
| Supply chain, G1.6 | Pinned, checked, built from the tag, listed | ALC_CMS.2: what the product is made of is listed. ALC_DEL.1: how it reaches the user safely | Used as questions. The checksums, attestations and list of parts answer them | The programs are not signed (Ch18). G1.6.14, G1.6.22 |
| Residual risk, G1.7 | Recorded, placed, given a time, accepted | ALC_FLR.2: how a fault is reported, followed and repaired. AGD_OPE.1, AGD_PRE.1: guidance | [SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md) and [the guide](guide.md) were not compared with each element | G1.7.4, G1.7.5. Nobody has followed the guide from start to end (Ch7) |
| This case, G1.8 | Each piece of evidence shows what its goal claims | ATE_FUN.1 and ATE_COV.2, for tests alone | Used as the method of the review | Two goals looked at. G1.8.4 to G1.8.6 |
