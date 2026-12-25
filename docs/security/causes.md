# The cause behind a security fault

A fault that is only repaired comes back in another place. This page says how
the project looks for the cause, and what it has found. It is NIST SSDF's RV.3,
in the size one maintainer and agents can keep up.

## For each fault

What counts is a security fault in the product, or a security check that did
not check what it said. Its issue is closed with three answers, one or two
sentences each:

1. **Cause.** Why could this be made, and why did nothing notice? "A mistake"
   is no answer.
2. **Elsewhere.** Where else could the same be, and what came of looking there?
   Each one found gets an issue.
3. **From now on.** What catches this kind of fault next time: a test, a
   check, a type that does not allow it, a rule in `CONTRIBUTING.md`? If
   nothing does, why not?

## Before each release

Whoever prepares the release reads the faults closed since the last one, side
by side. Causes that come back are added below, with what was changed because of
them. If none do, that is written too, with the date.

## What was found

### 25 December 2026: the first look, over the faults up to then

**A check that passed without checking all it said.** Two tests that search the
source left out most of two files (#1664). Several tests passed when the
computer did not let them make a link, and said so only where a passing run
does not show it (#1668). The check of the plugin let hooks through: the threat
model said so from 8 December 2026, and nothing was done about it until #1692.

- **Cause:** the tests were seen to pass, and nobody asked what they leave out.
  For the plugin the gap was written down and left.
- **Changed:** a test that cannot make what it needs fails in CI. A page of
  results says what each check does not show. From now on, an agent told to get
  past a new security check reviews it (`CONTRIBUTING.md`, "Pull requests").

**A check that lets through what it does not know.** The first version of the
plugin's check (#1692) looked for bad forms, and that of the npm packages'
check (#1691) did not read all that pnpm reads. Reviews got past both, in at
least seven and three ways.

- **Cause:** the check read a file in another way than the program that uses
  it, and what it did not know it let through.
- **Changed:** both now take only the forms in use, and refuse the rest. From now
  on, a new check of a file starts that way.

**One rule, kept in some places and not in others.** af-mcp kept to its allowed
folders when it opened a file, but not when it wrote a report through a link
(#693). It refused a link to another computer for one tool, but not for the
others (#1123).

- **Cause:** the rule was written where the first need was, and each new path
  had to remember it.
- **Changed:** every path goes through `crates/af-mcp/src/paths.rs`. The tests in
  `crates/af-mcp/tests/paths.rs` and `cited_file.rs` try links on opening,
  saving and reading a cited file.
