# What must hold after any edit

Most tests here try one thing a user does and check what comes of it. These
try thousands of made-up sequences and check what must hold after every one of
them (#1495). They look for what nobody thought to write a test of.

## The properties

| | After any sequence | Where |
|---|---|---|
| **S1** | A command refused, or one that changes nothing, changes nothing: the case, its revision, the change record, Undo and Redo | af-session |
| **S2** | A command applied makes the next revision, and its record names exactly what it created, changed and deleted | af-session |
| **S3** | A command applied leaves a case that is written, and read strictly is the same case | af-session |
| **S4** | Undo gives exactly the case before, Redo exactly the case after; all undone, the case is as it was opened; and "not saved" is said exactly when it is so | af-session |
| **S5** | The same commands made again on the case as it was opened give the same case and the same ids, which is how a proposal is accepted | af-session |
| **S6** | Nothing inside a pattern's copy is changed but by the use that made it, its removal, or Instantiate | af-session |
| **C1** | The case changes only by an edit, Undo, Redo or an accept, and never while a proposal is open: no finding, mark, request, proposal or rejection changes it, a person's or an agent's | af-api |
| **C2** | What is refused changes neither the case nor the review | af-api |
| **C3** | An accept, of one proposal or of a chain, is one step: Undo gives exactly the case before it | af-api |
| **C4** | The document's revision never goes back | af-api |
| **C5** | The review written as a report, and opened on the case, is the same review | af-api |
| **C6** | A recovery copy, restored on the file as it was opened, gives the same case and the same review | af-api |

The tests are `crates/af-session/tests/properties.rs` and
`crates/af-api/tests/properties.rs`. The first starts from 13 sample cases:
plain, modular, with shared support, challenged, in two languages, with
patterns. The second starts from one, and works as a person and an agent do.

## A sequence, and a failure made again

A sequence is a seed. The seed chooses the case and the commands, some of them
on elements they do not fit, so refusals are tried as well. The same seed is
the same sequence on every system.

A sequence that breaks a property is cut down to the commands that still break
it, and printed with its seed:

```bash
AF_PROPERTY_SEEDS=1047 cargo test -p af-api --test properties           # that one again
AF_PROPERTY_SEEDS=0..5000 cargo test --release -p af-session --test properties   # many more
```

What is found is fixed with a test of its own, named for what went wrong: the
seed may mean another sequence once the commands change.

## When they run

- **On every pull request** that changes the core: 200 seeds of the first and
  70 of the second, in a few seconds each.
- **Each week**, the **Properties** workflow: 20,000 seeds not run before, and
  the mutation run below. It also opens the files made to be slow of
  `cargo run --release -p af-api --example hostile -- all` (#1681).
  On Windows it uses the desktop application, and fails when its webview
  connects to another computer (`network-check.mjs --use`, #1679).

## Would the tests notice?

A test that passes says little until it has been seen to fail. A mutation run
changes the code in one place at a time, such as `==` to `!=`, or a function
that does nothing, and runs the tests. A change they do not notice, a
survivor, is something they do not check.

It runs over the session's history, change record and replay
(`lib.rs`, `record.rs` and `replay.rs` of af-session), as every edit, Undo and
accept goes through them. `.cargo/mutants.toml` says which files, and names each
survivor that is no gap with the reason. The workflow fails when another
survives.

```bash
cargo install cargo-mutants@27.1.0 --locked
cargo mutants -p af-session --test-package af-session
```

The first run (22 December 2026) made 130 changes, of which 94 compiled. The
tests noticed 68 and missed 26:

- **Reads nobody checked**, such as whether Undo is offered and what is not
  saved after a failed save: now tested.
- **A merge of change lists written by hand** in af-session: eight survivors.
  libSACM's own comparison of two cases replaced it, and the code is gone.
- **Two that make no difference** to any case a user can reach: in
  `.cargo/mutants.toml`, with why.

The sequences themselves found one defect: an accept that was refused could
leave the review with its open proposal closed. It is now refused before
anything is changed.

There is no score to reach. A survivor is read, and answered with a test, with
simpler code, or with a line in that file saying why it does not matter.

## What this does not show

- Only the commands the generator makes are tried. Instantiate, the repair of
  a join, relinking and a few more are left to their own tests.
- The samples are small. Speed on large cases is another matter: the
  [responsiveness plan](../roadmap/responsiveness.md).
- A property says what must hold of any case, not that an edit did what the
  user meant: that is each command's own tests, and the
  [GSN to SACM mapping](../standards/sacm-gsn-mapping.md).
