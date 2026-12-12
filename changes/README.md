# Changelog fragments

A pull request that changes what a user notices adds its changelog entry
here, as a file of its own, instead of editing `CHANGELOG.md`. Two pull
requests then never change the same lines, so they never conflict over the
changelog. A release folds the fragments into its section of
[`CHANGELOG.md`](../CHANGELOG.md) and removes them.

## Name

`<issue>.<group>.md`, for example `1081.security.md`, where `<issue>` is the
number of the issue the change answers (or of the pull request, when there
is no issue) and `<group>` is one of:

| Group | For |
|---|---|
| `upgrading` | what the release does to the files of the one before |
| `added` | a new capability |
| `changed` | a change to how something works |
| `deprecated` | something that will go |
| `removed` | something gone |
| `fixed` | a defect fixed |
| `security` | a vulnerability fixed, named with its advisory, or a protection added |

A second fragment for the same issue adds a word: `1045-browser.fixed.md`
(lower-case letters, digits and hyphens).

## Text

One or more entries, as they will read in the changelog: each starts `- `,
and its next lines are indented by two spaces. Words for a user rather than
for a developer, ending with the issue: `(#1081)`. No heading: the group is
in the name.

```markdown
- **The desktop window stays on the application.** A link or a script in
  the page can no longer take the window to another page (#1081).
```

## Check and release

```bash
cargo xtask changelog            # check the fragments, and print the section they would make
cargo xtask changelog --check    # check only (CI runs the same check as a test)
cargo xtask changelog release 0.4.0-alpha.2 2026-12-20   # the release pull request: write the section, remove the fragments
```

`## [Unreleased]` in `CHANGELOG.md` stays empty; the check fails while it
holds an entry. A tag is refused while a fragment is left here, since its
notes would miss it.
