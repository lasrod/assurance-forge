<!--
Keep this short. A reviewer should be able to tell what changed and why
without reading the diff first.
-->

## What and why

<!-- What this changes, and the problem it solves. Link the issue. -->

## Verification

<!--
What you ran, and what it said. Name the tests. For an interface change, say
what you checked in the running application.
-->

- [ ] `cargo xtask check --changed` passes, or what it could not run here is named
- [ ] New or changed behaviour has a test
- [ ] A change a user would notice has its changelog fragment in `changes/` (`changes/README.md`)
- [ ] `ARCHITECTURE.md`, or the page of the part in `docs/architecture/`, is updated if what it describes changed
- [ ] For a change to the interface or the layout: `pnpm --dir ui verify` passed, and its summary and before and after images are here
