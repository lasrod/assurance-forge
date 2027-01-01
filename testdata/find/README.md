# Searches with known answers

`searches.toml` holds searches of the samples, each with what a search must
find (#1918; [its page](../../docs/architecture/find.md), "How it is known to
work"). The answers were judged by reading the cases, not from what the search
gave. `crates/af-find/tests/searches.rs` runs them.

A search has:

- `case`: the file, from `testdata/`.
- `typed`: what the user types.
- `task`: what it stands for.
  - `identifier`: the element comes first, alone in its group.
  - `cites`: the elements that cite the document are these and no others, and
    lead; those in `mentions` have the words and do not cite it.
  - `every`: the elements with every word are these and no others.
  - `subject`: one of these is in the first five of all that is found.
  - `absent`: no element has every word, and the words in `nowhere` are said to
    be in none.
- `right`: the identifiers.

When a change of the rules makes one fail, read the case again before the
answer is changed.
