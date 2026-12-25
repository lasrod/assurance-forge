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
computer did not let them make a link, and did not say so (#1668). No test
noticed that the check of the plugin let hooks through (RL6 in the
[threat model](threat-model.md#b11-the-build-and-release-path)).

- **Cause:** each was seen to pass, and to fail for one wrong input. Nobody
  asked what it leaves out.
- **Changed:** a test that cannot make what it needs fails in CI. A page of
  results says what each check does not show. A new security check is reviewed
  by an agent told to get past it.

**A check that refuses what is known to be bad.** The first versions of the
plugin's check (#1692) and of the npm packages' check (#1691) each looked for
bad forms. Reviews got past both, in seven and in three ways.

- **Cause:** the check read a file in another way than the program that uses
  it, and what it did not know it let through.
- **Changed:** both now take only the forms in use, and refuse the rest. A new
  check of a file from outside starts that way.

**One rule, kept in some places and not in others.** af-mcp kept to its allowed
folders when it opened a file, but not when it wrote a report through a link
(#693). It refused a link to another computer for one tool, but not for the
others (#1123).

- **Cause:** the rule was written where the first need was, and each new path
  had to remember it.
- **Changed:** every path goes through `crates/af-mcp/src/paths.rs`, and one
  test tries each of them (`a_link_out_is_refused_on_every_path`).
