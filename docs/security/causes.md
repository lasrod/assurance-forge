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
- **Changed:** every path goes through `crates/af-files/src/paths.rs`. The tests in
  `crates/af-mcp/tests/paths.rs` and `cited_file.rs` try links on opening,
  saving and reading a cited file.

### 26 December 2026: before release 0.8.0

Read side by side: the slow files (GHSA-6pgw-4gq8-798m, #1681), the two numbers
at their largest (GHSA-cg74-rv8p-pwgj, GHSA-xfcc-2xjx-6hc9), WebRTC (#1722), the
files a browser page names (#1739), the addresses of What's New (#1741) and the
keys on a command line (#1742).

**Work that grows faster than the file.** After the first slow shapes of a case
were repaired, the same was found in a pattern's tokens and parameters, in the
glossary, in the files a case cites and in an import.

- **Cause:** a search of all the others for each one is quick on every case the
  project has, and the first repair looked at drawing and problems only.
- **Changed:** `cargo run --release -p af-api --example hostile -- all` opens a
  file of each such shape and says how long each reading takes. It is run by
  hand, as times differ between computers: nothing in CI fails when a new
  search of this kind is written.

**A number from a file, and one more.** The next identifier, and the next id of
a review, were each the highest one read and one more, which the largest number
has not. The overflow check, there to stop a wrong number, then stopped the
application.

- **Cause:** the number was taken for one the application had written itself.
- **Changed:** after the largest identifier the lowest free one is given, and a
  report numbered above 999,999,999 is refused, each held by tests.

**A check that lets through what it does not know**, again: the desktop opened an
address that looked like one of the project's pages (#1741). It now opens those
of its own list. What a script in the page could still do is in
[the threat model](threat-model.md#b3-the-system-webview-and-the-native-boundary), NB5.

### 27 December 2026: before release 0.9.0

Read side by side: the lookups on another computer (GHSA-8pc4-5vmj-c8c6), the
agents' permissions and sessions (#1737, #1761, #1815), the command that Connect
shows (#1819), the downloads without a checksum (#1726) and the release that did
not wait for its checks (#1758).

**One rule, kept in some places and not in others**, again. af-mcp checked each
link before it followed it, and the desktop did not. When the desktop was given
the same walk, the recovery copies, the report, the pattern library, the recent
files and af-mcp's own two listings were each found to look at the disk without it,
one after another.

- **Cause:** the check was a function that each place had to call, and a call to
  the file system beside it looked like any other. A test with a stand-in for
  the disk does not see such a call either.
- **Changed:** every direct call to the file system in `af-files`, `af-mcp` and
  `af-desktop` was gone through, by its author and by a reviewer told to prove the
  list wrong, who found two more. Listing a folder is now one of the questions
  the stand-in sees. Nothing in CI fails when a new direct call is written.

**A check that lets through what it does not know**, again: two ways of writing a
path were taken for one on this computer. A path is now taken apart into the forms
known, and any other is refused.

### 30 December 2026: before release 0.10.0

Read: the case that asks for more memory than there is (GHSA-32q3-jhfh-cvgx),
the one security fault closed since 0.9.0.

**Work that grows faster than the file**, again. The slow files listed on 25 and
26 December had at most half a million lines between their elements. A file under
the size limit can have millions, and it ended the browser's core. The reviewer
of the first repair, told to get past it, found four more ways with few lines:
claim points, long ids, and long texts shared or cited by many. Told so again,
it found nine more, such as a package's id at each of its elements.

- **Cause:** the sizes in the list were chosen so that each file opened in some
  tens of seconds. The largest file that is still read was not tried for every
  shape. And the first two repairs listed what the view repeats today, one kind
  at a time, which misses the kind nobody thought of.
- **Changed:** what a view holds is counted before it is made, lines and points
  by number and repeated text by size, on every way a file comes in but the
  three FL2 names. The text is counted by one rule for every kind of reference,
  so most new uses of one are counted already; a list made beside the view, as
  the evidence register is, needs its own bound. The shapes known are in the
  list, near the largest size that opens. The read itself was measured last:
  libSACM keeps at each element the id of the one it is in, and in a GSN
  Metamodel file the id a path leads to at each path. Both are now counted from
  the text, before the read. Measuring them found two more that held a Cancel
  unheard: claim points on very long lines, and very many defeated lines.
