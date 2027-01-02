# Recommended review: what the application can tell needs a fresh look (plan)

**Authority: plan, decided.** This page sets out how a "recommended
review" works. The maintainer asked for the plan on 17 December 2026
(#941) and ruled on it the same day: RW1 to RW8 as proposed, the packet
test of RW1 rather than a narrower one, nothing on the canvas, and Dismiss
asks for no reason. It is built after 1.0, but for steps 1
and 2, which the maintainer moved before February 2027 on 2 January 2027
([RK7](review-trust.md#2-checked-and-changed-since)). Once built, what was decided
is folded into
[`ARCHITECTURE.md`](https://github.com/lasrod/assurance-forge/blob/main/ARCHITECTURE.md)
and this page is removed.

Written on 17 December 2026 against `main` at `0daf3913`. Tracked in issue
#941.

## The need

The maintainer's idea, from 9 December 2026: mark the elements the
application can tell need a fresh look, because something they depend on
changed under them.

The case that raised it (#933): removing G3 from G1's relationship keeps the
relationship's description, which may still name G3. The application knows
this (`Removal::described`, `crates/af-gsn/src/commands/remove.rs`) and
the status line says it once. Then it is gone, and nothing reminds the
user later.

## What exists

The review already knows when a judgement no longer fits its node, but only
for the node's own text:

- **A finding is stale** when its node's role, identifier or statement has
  changed since it was filed (FI4, `af_review::State::Stale`). This is
  worked out from the case at each revision and never stored, so an undo
  makes it current again.
- **A "nothing found" mark is stale** in the same way
  (`Review::mark_state`, PK7). A mark is meaningful against the node's
  review packet, but what is compared is the node's own text
  (`FiledAgainst`), not the packet.
- **A challenge mark** (CR6) is stale the same way, too.
- **A review report** keeps the node texts reviewed, and reads findings back
  as current or stale (RA6, RR5).

What none of these sees is a change *around* a node: under it, beside it, or
in what its text depends on. A goal judged well supported stays "reviewed"
after its only evidence is removed.

## Signals the application has

| Signal | Where the application knows it | Which element needs the look |
|---|---|---|
| A relationship kept after a premise was removed, its description perhaps naming it (#933) | `Removal::described` | The relationship, shown through its conclusion |
| What supports a node, its context or its evidence changed since the node was last reviewed | The node's review packet then and now (the packet lists the node's surroundings) | The node |
| A defeat marked or cleared below a claim | The view's defeated marks | The claims above it (advisory only: DF9 draws nothing beyond the cross) |
| A pattern changed since a copy of it was used | Not known today: a use copies the pattern into the case (TP14), and whether the case can tell the pattern changed is to be found out | The copy's top node |
| An agent's proposal accepted beside a node | The review's accepted proposals (RR5) | The nodes the proposal changed |

## Decisions

| | Question | Decided | Why |
|---|---|---|---|
| RW1 | What makes a node "recommended for review"? | A node that has a review judgement (a finding, a "nothing found" mark or a challenge mark), and whose **review packet** has changed since that judgement, beyond its own text. Its own text changing already makes the judgement stale (FI4) | It reuses what the review already compares, and gives one rule for the second row of the table above. A node no one has reviewed is "Not reviewed" already, and needs no second word |
| RW2 | Is it stored? | **No.** It is derived at each revision from the case and the review, like FI4. What is kept is a digest of the node's packet, with each mark and finding, in the review report (not in the SACM file) | "One model": the case holds the argument, not the review's bookkeeping. Derived, an undo clears it as it clears a stale finding |
| RW3 | The other signals (#933's description, defeats, patterns, proposals) | Covered by RW1 where they change a reviewed node's packet. #933's description becomes a review signal only through its conclusion's packet; nothing new is kept for it | One rule is easier to trust than five. Each extra signal can be added later if RW1 misses it in use |
| RW4 | Where does it show? | In the node's **Review** section of Element Properties, and in the Review tab's list as a state beside current and stale ("Changed around it"). **No mark on the canvas** | No new GSN notation: the maintainer ruled on 9 December 2026 that a fact GSN does not draw goes in Element Properties, never as a new mark on the canvas |
| RW5 | Is it a problem in the Problems list? | **No.** Problems are about the argument; this is about the review of it | Keeps Problems a list of things wrong with the case. The Review tab is where a reviewer works |
| RW6 | What clears it? | A new judgement of the node: a finding filed, or a pass marked as having found nothing, against the packet as it is now. **Dismiss** clears it too, kept in the review report as dismissed with the packet digest it dismissed | A reviewer must be able to say "looked, still fine" without filing anything. Recording the dismissal keeps the record honest |
| RW7 | What does an agent see? | The MCP `review` tool lists these nodes with their state, and the review packet says what changed in it since the last judgement, so an agent asked to review again starts there | An agent reviews by packet; telling it what changed saves a full pass |
| RW8 | Does it reach a review request? | **Review changed nodes** in the Review tab makes a review request of every node RW1 marks | One click from "these need a look" to "an agent, look at these" |

## What it is not

- It does not judge the change. "Recommended for review" says something
  changed around a judgement, not that the judgement is now wrong.
- It does not cover nodes never reviewed. Those are "Not reviewed" today,
  and stay so.
- It adds nothing to the SACM file, and no mark to the diagram.

## Steps, once decided

1. **The packet digest.** `af-review` keeps a digest of the node's packet
   with each finding and mark (RW2), written in the review report and read
   back from one. A report without digests reads as today.
2. **The state.** `Review::state` and `Review::mark_state` gain "changed
   around it" (RW1), derived at each revision. Tests over the samples: a
   change under, beside and above a node, and an undo.
3. **The interface.** The Review section and the Review tab show it (RW4),
   and Dismiss (RW6), designed first by the
   `datum-ui-experts:ui-interaction-designer`. English and Japanese.
4. **Agents.** The `review` tool and the packet say it (RW7),
   `cargo xtask mcp-reference`; Review changed nodes (RW8).

Each step is a pull request of its own, with a changelog fragment where a
user would notice.

## Answered by the maintainer (17 December 2026)

1. RW1: the packet changed is the test, a change higher up included; not
   the narrower list of what is directly under the node and its evidence.
2. RW4: nothing on the canvas.
3. RW6: Dismiss asks for no reason. The report keeps that it was
   dismissed, and against which packet.
