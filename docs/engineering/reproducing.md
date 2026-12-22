# Making a build again

What a release is built from, what is pinned, and how far two builds of one
commit are the same files (#1498).

## What is pinned

| What | Where | Held by |
|---|---|---|
| Rust | `rust-toolchain.toml`, one exact version | rustup reads it, here and in CI; the release's manifest is refused with another |
| Node.js | `.node-version`, one exact version | CI's `setup-node` reads it; the release's manifest is refused with another |
| pnpm | `packageManager` in `ui/package.json` | CI's `action-setup` and Corepack read it; the release's manifest is refused with another |
| Crates | `Cargo.lock`, with checksums | The release starts with `cargo metadata --locked` and ends by comparing the locks with the commit |
| npm packages | `ui/pnpm-lock.yaml`, with integrity hashes | `--frozen-lockfile` |
| The guidelines | The submodule's commit | `cargo xtask sccg-verify` |
| Tools in the workflows | A version for each `install-action`, a commit for each action | The Security workflow |

Dependabot proposes the next version of the actions, the crates, the npm
packages and Rust. The newest Node.js is taken by hand.

Each release's `release-manifest.json` records the commit, the tools that ran
and their versions, the SHA-256 of `Cargo.lock` and `ui/pnpm-lock.yaml` as
committed (`git show <tag>:Cargo.lock | sha256sum`), the guidelines' commit,
and the SHA-256 of every file.

What is not pinned: the runner's own image (its linker, the WebView2 and
WebKitGTK headers, Xcode), and what the Tauri bundler downloads (NSIS,
linuxdeploy). GitHub moves the images; the release's log names the one used.

## Making one again

From a clean checkout of the tag, on Linux:

```bash
sh scripts/reproduce.sh <out>    # af-mcp and the web application, with their SHA256SUMS
```

The **Reproducible build** workflow runs it twice, on two machines and in
folders with different names, and fails when a file differs. It runs each
week and on a change to the pins. It is not a required check.

## What it shows, and what it does not

**First compared on 22 December 2026**
([the run](https://github.com/lasrod/assurance-forge/actions/runs/51146895351)):
two builds of one commit, on two Linux runners, in the folders `one/` and
`another/place/two/` and with two different Cargo folders. All 391 files were
the same, af-mcp and both WebAssembly modules among them.

So, for af-mcp on Linux and the web application, neither the folder, the
machine nor the moment changes the result, with the tools pinned above and
the same runner image.

It does not show:

- **that the desktop packages can be made again.** The installers, the `.dmg`
  and the `.deb` hold time stamps, and af-desktop itself has not been
  compared;
- **anything for Windows and macOS**, where nothing has been compared;
- **that another Linux gives the same af-mcp**: the linker and the C compiler
  come from the runner's image;
- **that the web application as deployed is the same files**: a deployment is
  built with its channel (`AF_BUILD_CHANNEL`) and which agents it tells of,
  which a build made by hand leaves empty.

A release's own evidence is its attestations
([checking a download](../security/guide.md)): that its files came from this
repository's workflow, at that commit.
