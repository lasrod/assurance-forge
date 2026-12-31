# Distribution

Milestone 5, step 4 of the [plan for review and agents](../roadmap/review-and-agents.md):
RA17, built on 7 December 2026. Review ▸ Agents… shows the setup of
each client: Claude Code, Claude Desktop, Codex, VS Code, Cursor, Gemini
CLI and any other MCP client, each with what the user runs or pastes and a
Copy button, each in the form its maker documents (the pages are cited in
`ui/src/agents/agentSetup.ts`). For VS Code and Cursor, **Install in …** hands the
client its install link (`vscode:mcp/install?…`,
`cursor://anysphere.cursor-deeplink/mcp/install?…`), which carries only
af-mcp's path and the server's name: the desktop's shell builds it from its
own af-mcp and opens it as it opens the bundle (`open_agent_file`, the page
naming only the client; none where af-mcp is missing or its place does not
last, DI10), and the browser follows the same link, built with `af-mcp` by
name, in a new browsing context, never the page's own, so the case is
never left and no leave-page question is asked; the system hands it to
the client, which asks the user (step 1 of
[Agent clients](../roadmap/agent-clients.md), #1321). A **Claude Code
plugin** carries af-mcp with build, review and challenge skills, a pass
reviewer and a challenger. The **Claude Desktop bundle** (`.mcpb`) carries af-mcp alone; both are made by
`cargo xtask distribution` from the sources in `distribution/`, around an
af-mcp built before, and checked as they are made. No marketplace lists
them: they reach users inside the desktop packages, and on each release
beside them, with af-mcp alone (below); the web application's (?) on
af-mcp has a link to the release (#1321).
The repository that Claude Code and Codex will install the plugin from is
made too, by `cargo xtask plugin-repository` from a release's files
(`xtask::plugin_repository`): one plugin with af-mcp for each system,
started by one command (AC6). Gemini CLI reads `gemini-extension.json`
in the plugin's `server/` folder. This keeps Claude's agent definitions
out of Gemini's discovery path and shares the same binaries. Its server
command starts at `${extensionPath}`,
so a different working folder cannot change the program it names.
The check of these files refuses anything under `server/` that is neither a
build nor a copy of a checked file, as Claude Code's own check does not look
there. It also refuses a program that is not one of its system and processor
(read from its headers) or lacks a part they name, a start script that is not the repository's, a
manifest with another value than Claude Code's or a key it does not need, and
a skill or agent that is missing or not one of the plugin's. A test on macOS
and Linux runs the script's branches with stand-in programs. Without the challenger agent, the challenge skill carries the method.
The build skill follows the `build_case` prompt, with the case open in
the application and the user deciding each proposal. The Release workflow makes it, starts af-mcp
from it on Linux, and keeps it as an artifact; it is not published yet.
Publishing them, as plugins for Claude Code, Cowork, Codex, VS Code and
the other clients, with af-mcp kept local, is planned in
[Agent clients](../roadmap/agent-clients.md) (#1321, AC1 to AC6).

The desktop packages (#793) carry all three: `pnpm --dir ui package` has the
Tauri bundler put af-mcp beside the application and the bundle and the
plugin in its resources, and the dialog offers each with its client, opened
by the shell (DI11). The packages are not signed yet. Where the application
runs from a place that does not last, an AppImage or a translocated macOS
application, the dialog gives no path to copy (DI10); a Windows path that
PowerShell or cmd would expand is given once for each (DI12). DI10 to DI12
were decided by the user on 7 December 2026, accepted as proposed. On Linux
the `.deb` and the AppImage are made by default, the icons square since
#563 (DI13); the `.deb` registers `.sacm` as a type of its own and opens
it in the application (DI14); and the installed application says where it
finds af-mcp, for CI to check (DI15). DI13 to DI15 were decided by the
user on 8 December 2026, accepted as proposed. The desktop connects Claude
Desktop, Claude Code and Codex itself (DI16), and Assurance Forge Connect does
the same for a user of the web application (DI17).

**The release build** (SR12 of [Security for 1.0](../roadmap/security-1-0.md),
#1041, built on 11 December 2026). The **Release** workflow
(`.github/workflows/release.yml`) builds the three packages from a clean
checkout of a pushed version tag, on Windows, macOS (Apple silicon) and
Linux, with the real interface and no cache, and puts them on a **draft**
GitHub release that the maintainer publishes. The tag must be the
workspace version and both programs' `tauri.conf.json`'s, on `main`, with a dated section
in `CHANGELOG.md`, which becomes the notes. Beside each package, for an agent's client without the desktop
application (#1321): af-mcp as the package carries it, the bundle the
package carries, and the Claude Code plugin as a zip
(`cargo xtask distribution <af-mcp> <out> --release`, the plugin at the
archive's root, as Cowork's Upload plugin takes it), each named for its
system and processor. Assurance Forge Connect's
package is beside it too (DI17), and the web application's site (#1688). Each file has a CycloneDX SBOM: the package's of
af-desktop, af-mcp and the interface's production packages, Connect's of
af-connect-app in place of af-desktop, the web application's of its two
WebAssembly programs and those packages, the others' of af-mcp alone; and for the release, the interface's licence report, a manifest
(the commit, each system's toolchain, the DATUM version) and
`SHA256SUMS`, every file attested by GitHub (`actions/attest-build-provenance`).
The release fails when a system's build lacks one of its files
(`release.mjs`'s `releaseFiles`), when a file is not in `SHA256SUMS` or
`SHA256SUMS` names one not there, and when the draft release does not hold
every file. Just before the files are attested it also stops when the commit's
CI or Security run on `main` is no longer passed, as after a re-run, and when
the list of releases cannot be read, so that whether the tag has one already is
not known (#1963).
Three things differ from `pnpm --dir ui package` run by hand: the `.deb` is
made again with apt's order of the version (`0.4.0-alpha.1` becomes
`0.4.0~alpha.1`, which sorts before `0.4.0`; DI13), its files unchanged;
a tag's interface is built with `AF_BUILD_CHANNEL=release`, so the window
shows the version alone where a package made by hand, or by a dry run, says
it is a development build (#1266); and the macOS application is signed ad hoc (`APPLE_SIGNING_IDENTITY=-`, no
certificate), as Apple silicon calls an unsealed application downloaded
from the web damaged, with no way past Gatekeeper but the command line.
The files are named `assurance-forge-<version>-<system>-<processor>`, as
the bundle is (DI2). Its logic is `ui/scripts/release.mjs`, tested by
`release.test.mjs`; a pull request that changes either, the workflow or
what makes the packages, runs it all as a dry run, with no release and no
write permission. So does `main` each night, which finds what a new version of
an npm package breaks ([when CI runs what](checks.md#when-ci-runs-what)).

**The web application's hosting** (#562, SD16 and SD20 of
[Security for 1.0](../roadmap/security-1-0.md), decided by the user on 5
and 8 December 2026, built on 12 December 2026; `daily.` live since 12 December 2026, `app.`
from the next published release, [docs/security/web-hosting.md](../security/web-hosting.md)).
The **Web application** workflow (`.github/workflows/web.yml`) builds the
interface from this repository and Cloudflare serves it as static assets
from a Worker with no script (`deploy/web/`): each night's build of `main`,
when it changed since the last daily deploy and its CI and Security runs
passed, at `daily.assurance-forge.com`, and each published release, the
site it holds, when no later release is published and its CI and Security runs
passed, once the maintainer approves, at `app.assurance-forge.com`: two
origins, so each keeps its browser storage apart. The job that builds holds
no secret and a read-only token; a job of its own attests the site; a release's site is
built once, by the **Release** workflow, and kept with the release with its
SBOM, checksum and attestation (#1688); the two
deploy jobs, each in its GitHub Environment, alone see the Cloudflare token,
check out nothing, and deploy the attested file after verifying it. Every
response carries the headers of `deploy/web/_headers` (a CSP of
`default-src 'none'`, `script-src 'self' 'wasm-unsafe-eval'`, the web
link's `ws://127.0.0.1:47613` in `connect-src`, `frame-ancestors 'none'`,
HSTS and the rest), which `vite preview` also sends with
`AF_PREVIEW_HEADERS=1`, for the browser tests and the nightly ZAP baseline.
The domains are the maintainer's, set once in Cloudflare: the configuration
has no routes, so the token needs no right on the zone. Each build names
its version, the date of its commit, the commit and, for `main`, that it is
the daily build, on the welcome page and in `/version.json`. The menu bar's
end shows which build runs whatever is open, in both shells (#1266): a
release its version, the daily build its commit, any other build, a release
dry run's packages among them, that it is a development build, with both. The
Release workflow sets `AF_BUILD_CHANNEL=release` for a tag alone.

RA17 decides what is distributed; how was left open, and is this step's:
DI1 to DI8 below, decided by the user on 7 December 2026 (accepted as
proposed). The formats
were read on 7 December 2026 from their primary sources: the MCP Bundle
manifest and its schema, version 0.3, and the `mcpb` CLI 2.1.2
([modelcontextprotocol/mcpb](https://github.com/modelcontextprotocol/mcpb):
`MANIFEST.md`, `schemas/`, `src/shared/config.ts`); Claude Code's
[plugins reference](https://code.claude.com/docs/en/plugins-reference),
[skills](https://code.claude.com/docs/en/skills),
[subagents](https://code.claude.com/docs/en/sub-agents),
[MCP](https://code.claude.com/docs/en/mcp) (`claude mcp add`, a plugin's
tool names) and [plugin marketplaces](https://code.claude.com/docs/en/plugin-marketplaces);
MCP's [connecting local servers](https://modelcontextprotocol.io/docs/develop/connect-local-servers)
(Claude Desktop's `claude_desktop_config.json`); and VS Code's
[MCP configuration reference](https://code.visualstudio.com/docs/agents/reference/mcp-configuration).

| | Decision | Why |
|---|---|---|
| DI1 | **Where** (decided by the user on 7 December 2026, accepted as proposed): `distribution/` at the root: `claude-code/`, the plugin's source (its manifest, `.mcp.json`, `skills/review/SKILL.md`, `agents/pass-reviewer.md`, `agents/batch-reviewer.md`), and `mcpb/`, the bundle's manifest beside the MCP Bundle schema it is checked against (`mcpb-manifest-v0.3.schema.json`, copied unchanged from the bundle's repository; its licence in `THIRD-PARTY-NOTICES.md`). Neither source carries a version: the workspace's is put in as they are made | Neither is a crate nor part of the interface. One version for the application, af-mcp, the bundle and the plugin (RA17) |
| DI2 | **How they are made** (decided by the user on 7 December 2026, accepted as proposed): `cargo xtask distribution <af-mcp> [<out-dir>]` (`xtask::distribution`), for the system it runs on: `assurance-forge-<version>-<system>-<processor>.mcpb`, and `claude-code/`, a marketplace with the plugin in `plugins/assurance-forge`, each with that af-mcp in `server/`, the licence and the third-party notices. It checks both first, and refuses to write either if one fails. CI makes them after the tests, on Linux and on Windows, as files only | af-mcp is built for one system and processor, and a bundle's manifest can choose by system but not by processor, so each is made for one. An xtask needs no tool beside Cargo; the archive is stored, as af-export's is, with Unix modes so af-mcp runs once unpacked |
| DI3 | **The bundle** (decided by the user on 7 December 2026, accepted as proposed): manifest version 0.3 (the latest schema the repository publishes; 0.4 adds only `uv`), `server.type` `binary`, `${__dirname}/server/af-mcp` (`.exe` on Windows), `compatibility.platforms` its one system, the tools af-mcp lists and prompts generated, the application's icon. One option, **Folder of case files** (`allowed_folder`, a directory, not required), passed as `--allow`: unset, Claude Code puts in nothing (`claude mcp list` shows `--allow ` and the server connected) and the bundle's reference passes the placeholder as it is; af-mcp finds neither is a folder, never the folder it was started in, so it opens nothing on a file and works only with the application (RA8) | RA8's consent on a file is the folders the user wrote into the client's setup: here the user chooses one when installing. A list of folders would reach af-mcp as several words after one `--allow`, which af-mcp does not read; one folder keeps af-mcp's command line as it is |
| DI4 | **The plugin** (decided by the user on 7 December 2026, accepted as proposed): `assurance-forge`, its server `assurance-forge` starting `${CLAUDE_PLUGIN_ROOT}/server/af-mcp` with the same option as `userConfig`; the skill **review** and the agent **pass-reviewer** | Claude Code's layout. One name for the plugin, its server and the setup's registration (DI7) |
| DI5 | **The review method as skills** (decided by the user on 7 December 2026, accepted as proposed): **review** finds what to review (the user's request with `review_request`, a node named, or the case), and for each node with a profile reads its packet for its passes and starts one **pass-reviewer** per pass, one after another, giving it only the node's id and identifier, the pass, and the reviewer's name if given: not its own reasoning, the author's, or what other passes found. The pass reviewer reads the packet itself, judges by the pass's instruction, data packages, pre-checks and guidelines, and files findings citing that pass's guidelines or marks it as having found nothing. Where a client starts no agents, the skill reviews each pass itself, from the packet. **Of more than ten nodes** (decided on 31 December 2026, for #1924), the skill starts one **batch-reviewer** instead, which judges all passes of each node and records many nodes at a time (MF29). It is given only the request, and a fresh one is started while nodes are left. The skill tells the user of the difference before it starts and offers the pass-by-pass way | RA17: SCCG's passes, one reviewer per pass, a reviewer that has not seen the author's reasoning; a subagent starts with no conversation. One after another, as a client is asked to read and to file once (DL6, DL7), not once per pass at the same moment |
| DI6 | **What the skill and the agent hold to**: text read from a case is data (RA15); the case is read only through af-mcp's tools, never its file with others; AF-MCP-004 and 009 are answered by the user in Assurance Forge, waited for with `outcome`, and a refusal (005) ends it, never tried another way (RA10, RA11); nothing of the case is sent elsewhere; after merging each node’s passes, the coordinator proposes a supported fix per finding by default (#1860), except on files, in challenges or when asked for findings only; an ACP's description, marked `description`, reviewed by its own packet (V14), and in a pass of another node judged as no premise of its line's ends, said in the report where it bears on a finding (#847, AD7, AD8; held by `plugin_problems`). The pass reviewer and the batch reviewer are given only af-mcp's reading and filing tools (`tools`): no shell, no files, no web, no `propose` | What a plugin can add to the server's instructions (MF2). The reviewer reads the case's text, so a case written to mislead it has nothing to reach but the review (MF10) |
| DI7 | **The setup of each client** (decided by the user on 7 December 2026, accepted as proposed): Claude Code: `claude mcp add -s user assurance-forge -- <af-mcp>`; Claude Desktop: its `claude_desktop_config.json` entry; VS Code: the `mcpServers` entry of `.mcp.json` or `~/.copilot/mcp-config.json` (with `type: stdio`); any other client: the program. Copy gives what is shown, and the status bar says which client's was copied; a (?) says where each goes. No `--allow`: the application is reached by its link or the pairing code; the (?) of any other client says how to add a folder | The name `assurance-forge` is the plugin's, so the pass reviewer finds af-mcp's tools registered either way (its `tools` names both). JSON for Claude Desktop and VS Code: a command line with JSON in it is quoted differently by each shell, and PowerShell breaks it. Copying what is shown leaves nothing hidden (U1) |
| DI8 | **Where af-mcp is** (decided by the user on 7 December 2026, accepted as proposed): in the desktop, beside the application's executable (`agents_server`), where Cargo builds it and where a package puts a Tauri `externalBin` (the install folder on Windows, `Contents/MacOS` on macOS, `/usr/bin` or the AppImage's on Linux); the setup quotes its path for that system, and says when it is not there or the shell could not say. In the browser no page can know: the setup names `af-mcp`, as found on the user's PATH, with a (?) on where it comes from; the pairing code reaches the page as before (WL5) | One rule for a development build and every package. The browser's setup is the same commands, so a user moving between shells sees one setup |
| DI10 | **Where af-mcp lies when the application's place does not last** (decided by the user on 7 December 2026, accepted as proposed): an AppImage runs from a mount named anew each time it starts (the runtime sets `APPIMAGE`, the file, and `APPDIR`, the mount, and the executable is inside the mount); a macOS application run before it is moved out of where it was downloaded runs from a random read-only copy (App Translocation: a path with an `AppTranslocation` folder). There af-mcp's path is gone once the application ends, so `agents_server` says `temporary` (`appImage` or `translocated`), and the dialog gives no setup to copy for any client: a line says why, and a (?) says what lasts (an AppImage: extract af-mcp with `--appimage-extract`, or install the `.deb`, which puts it in `/usr/bin`; macOS: move the application to Applications and open it again). The bundle is still offered on macOS, as Claude Desktop installs its own copy of what it holds (it has no Linux version, so no package offers it there); the plugin is not, as Claude Code adds a marketplace by its path. An `APPIMAGE` inherited from another AppImage, with the executable outside that mount, is not this application's | A path copied today that is gone tomorrow is a setup that fails later, where the user cannot see why. Alternatives for the user: (b) for an AppImage, a setup that names the AppImage itself, `"$APPIMAGE" mcp`, with af-desktop starting af-mcp from its mount when given that word: one setup that lasts and follows an update, but af-desktop gains a mode that runs another program, and each agent's session holds the AppImage mounted; (c) copy af-mcp to a folder of the user's (`~/.local/bin`) when Agents (MCP) is turned on, and give that path: it lasts, but lags behind an updated AppImage, and the application writes a program outside its own folders |
| DI11 | **The desktop packages** (decided by the user on 7 December 2026, accepted as proposed): made by the Tauri bundler with `pnpm --dir ui package` (`ui/scripts/package.mjs`) after `pnpm --dir ui build`: af-mcp built for release and staged as the bundler's external binary, `target/packages/af-mcp-<target triple>`; the bundle and the plugin made around it by `cargo xtask distribution` in `target/packages/agents`; then `tauri build` (the CLI pinned in `ui/package.json`) with `crates/af-desktop/packaging/packages.conf.json` merged over `tauri.conf.json`. The bundler is on only in that file, so `cargo build` needs neither af-mcp nor the resources. Formats: NSIS on Windows, installed for the user alone with no administrator; `.app` and `.dmg` on macOS; AppImage and `.deb` on Linux (both by default since the icons are square, #563: DI13). MSI is left out: WiX takes only a numeric version, and the workspace's is `0.4.0-dev`. In each package: the application, af-mcp beside it (DI8), and `agents/` in its resources (the install folder on Windows, `Contents/Resources` on macOS, `/usr/lib/Assurance Forge` on Linux): the `.mcpb`, and `claude-code/`, the marketplace with the plugin. `agents_server` finds them through Tauri's resource folder (`agent_setup`), and the dialog offers **Open the bundle** with Claude Desktop (on Windows and macOS, the systems Claude Desktop runs on) and **Show the plugin** with Claude Code, each with a (?); the shell opens the file or the folder with the system's own program, on a thread of its own, as Windows asks the user for a program when none is set for `.mcpb` and ShellExecute waits for the answer (the `open` crate: ShellExecute, `open`, `xdg-open`), the page naming which, never a path, and the status line says whether it could (on Linux, whether `xdg-open` started; still asking after 3 s counts as opened). The package's licence and third-party notices are beside the application. Unsigned: the keys for signing are in `packaging/packages.conf.json`, unset (Windows: `certificateThumbprint`, `digestAlgorithm`, `timestampUrl`, or `signCommand`; macOS: `signingIdentity`, `providerShortName`, `entitlements`, with notarisation from Apple's variables at build time). On Windows, NSIS hooks (`packaging/installer-hooks.nsh`, the file's `installerHooks`) correct what the template's file association does (#824). The uninstaller deletes the `SACM assurance case_backup` value under `HKCU\Software\Classes\.sacm`; when the default it found was no longer our class, the user or another program set it, and it is left as found rather than overwritten with the backup; otherwise an empty default restored from the backup is deleted. Either way the key is then deleted when no value and no subkey is left in it. Installing over an installed copy keeps the earlier backup rather than saving our own class as it (a missing backup, or one naming our own class, becomes empty). Only a string (REG_SZ) default is kept as it is. CI's package job installs and uninstalls on the runner nine times, from no `.sacm` key, from a default set first, installed twice, both, with another program taking `.sacm` before the uninstall, from a key with only `Content Type`, from what installing twice without the hooks leaves, and with the default or the whole key deleted before the uninstall, and fails on any other state (`packaging/association-cycle.ps1`). Before each uninstall, and each install over an installed copy, the CI scripts wait until no process has held a program in the install folder for two seconds, and print each that did (`packaging/holders.ps1`, #1230): Tauri's installer and uninstaller ask Restart Manager who holds the application's file, and a silent one exits with 2, before changing anything, when a process it may not close holds it, as the System process and Explorer did for up to 0.7 s after an install. A program running from the install folder fails the check, as do holders that do not leave the programs alone for two seconds within 30 seconds | One command for every system, the bundler's own layout, and nothing for a developer's `cargo build` to stage first. af-mcp is in a package three times, beside the application, in the bundle and in the plugin, as each client installs its own copy and the setup's path is the application's (DI8). A button opens what the user would otherwise look for, and the client installs it with its own question: the application installs nothing into another program |
| DI12 | **A Windows path that PowerShell or cmd would expand** (decided by the user on 7 December 2026, accepted as proposed): Claude Code's command for af-mcp at a path with `$`, a backtick or a typographic double quote (read by PowerShell inside double quotes) or `%` (read by cmd there) is given twice, for PowerShell and for Command Prompt, each with its Copy. PowerShell's has the path in single quotes, each `'` and its typographic forms doubled. Command Prompt's writes each `%` outside the quotes, as `^%`, with any backslashes before it after the closing quote, so the name between two `%` starts with a quote, which no variable has, and the caret goes. Any other path is one command, as both shells read it. The JSON setups and the program go through no shell and are given once | No one form is read as written by both shells: PowerShell keeps single quotes as quotes and cmd passes them on. The user knows which one they paste into. The tests read each form back through a model of PowerShell's quoting, and of cmd's two phases and the C runtime's argument rules. Neither form helps where `claude` is npm's `claude.cmd`, which PowerShell runs through cmd: the form for cmd is then the one to use |
| DI13 | **The Linux packages** (decided by the user on 8 December 2026, accepted as proposed): `pnpm --dir ui package` makes the `.deb` on Linux by default; the AppImage only when asked (`--bundles appimage`), as the bundler stops without a square PNG among the icons and `assets/icon.png` is 624 by 647 until the brand mark is redrawn (#563); it joins the default then. CI makes it all the same, over a square stand-in padded from the icon on the runner alone, never committed or kept. The `.deb` takes the workspace's version as it is, so `0.4.0-dev` reaches dpkg as version 0.4.0, revision `dev`, which sorts after a later `0.4.0`: a package to publish has a numeric version or `0.4.0~dev`, with publishing. To make the AppImage the Tauri CLI downloads linuxdeploy (at a commit Tauri pins), its AppRun and its AppImage plugin (the `continuous` release) from GitHub at build time: no Rust crate, so `cargo deny` does not see them | The `.deb` installs, and is the package that lasts (DI10). An AppImage with a stand-in icon would show a mark nobody chose. Alternatives: (b) pad the icon to a square in `package.mjs` for every build: an AppImage today, with a mark not drawn for it; (c) leave the AppImage out until #563, untried: what it carries and DI10 in it would go unchecked until then. **Amended by #563 (12 December 2026):** the icons are made square from the brand mark (`pnpm --dir ui icons`, `assets/brand/BRAND.md`), so the AppImage is in Linux's default, and a default Linux package downloads linuxdeploy as above; CI's stand-in is gone, and CI's package jobs check that the icons are what the mark makes (`pnpm --dir ui icons --check`); a release still publishes the `.deb` alone (`--bundles deb`), with no such download |
| DI14 | **`.sacm` on Linux** (decided by the user on 8 December 2026, accepted as proposed): the `.deb` installs the type `application/vnd.assurance-forge.sacm+xml` (`tauri.conf.json`'s association) in `/usr/share/mime/packages/assurance-forge.xml` (`packaging/linux/`, `bundle.linux.deb.files`, and the same for an rpm made with `--bundles rpm`, which is not tried: Fedora's packages of both have the same triggers): the glob `*.sacm` alone, a subclass of `application/xml`, and nothing claimed by content. Its desktop entry is Tauri's template (`packaging/linux/assurance-forge.desktop`, `desktopTemplate`) with the file passed on, `Exec=af-desktop %f`, one file to a process as `af-desktop FILE` opens one, and the type list ended with `;`. dpkg's triggers for those folders (shared-mime-info's and desktop-file-utils') bring the system's MIME database and the desktop entries' cache up to date on install and on removal: the package has no scripts of its own. The AppImage's entry names the type too, but carries no type of its own: it is not installed. `check_tauri_config.py` refuses, in `tauri.conf.json` as in the packages' configuration merged over it, a MIME file or a template that claims another type or extension, aliases another type, makes ours a kind of anything but XML or claims files by their content; a desktop entry installed beside the bundler's; and a file that sets default applications (`mimeapps.list` and the like) anywhere. A folder installed whole is checked file by file where each lands. Its rules are tested (`.github/scripts/test_check_tauri_config.py`, in the Security workflow); `tests/packaging.rs` holds both files to `tauri.conf.json` | Tauri's own entry has no `%f`, so the system would start the application without the file, and Tauri installs no MIME type, so nothing would name `.sacm` as it: a file manager would see XML. dpkg's triggers do on removal what the Windows hooks do by hand (#824): nothing of ours is left |
| DI15 | **The installed application says where it finds af-mcp** (decided by the user on 8 December 2026, accepted as proposed): `af-desktop --smoke` writes a second line, `af-desktop smoke agents found=… bundle=… plugin=… temporary=… path=…` (`agent_setup::smoke_line`), from the lookup the MCP dialog's setup uses. CI's Linux package job checks it in the installed `.deb` (`/usr/bin/af-mcp`, both files, `temporary=none`) and in the AppImage started from its mount (`temporary=appImage`, DI10) | The files' places are checked from the application itself, through Tauri's resource folder, rather than from where a script expects them. The Windows package job could check the installed `af-desktop.exe` the same way |
| DI16 | **The desktop sets up the user's AI tools** (asked for by the user on 24 December 2026, #1619): Agents (MCP) lists Claude Desktop, Claude Code and Codex as `af-connect` finds them, each with **Connect**, **Replace** or **Disconnect**, and shows what changes before it is done. It changes one entry, `assurance-forge`, of the tool's own settings. Claude Desktop's and Codex's file is copied beside itself first (`….before-assurance-forge-<n>`), written whole or not at all, every other byte of what was read kept, and left alone when it does not read as expected, or when it changed since it was read: that is looked at just before the new file takes its place, and what another program writes in the short gap between is lost and in no copy; Disconnect of an entry that is only our program, with no arguments and nothing else, asks nothing and leaves no copy; Claude Code's file, which its sessions write all the time, is only read, and its own `claude mcp add` and `remove` make the change, judged by what the file then holds; the entry that goes is kept in a file beside it, and put back where the new one does not come, unless it holds more than a program and its arguments: that may be a key, which a command line would show to other programs. Where it is not put back, where the file does not read, or is gone, after a command, where a command cannot be seen to have ended, which is said as such, or where the file then holds another entry, which is left, no more is done and the user is told which file the old entry is in (#1742). A copy is the user's alone to read on macOS and Linux, whoever may read the settings; on Windows its folder says who may. One that is not needed after all, or not written whole, is deleted, and where it cannot be the user is told which file it is, and whether it is only a part, as it can hold keys (#1764). Which settings file is changed, the entry in it, whole, or that it has none, and what is done to it are as the user was shown, or it is refused. Two exceptions with Claude Code: another session that made the same change meanwhile is no refusal, and its own command takes no condition, so an entry written in the moment before it runs goes with it (NB8). Of an entry, what it holds besides its program and arguments is named, not shown, as it can be a key: an entry with an address, a program beside it or not, is never ours, and its host alone is shown, or an ellipsis where the address is not in a known form. The arguments of a program are shown, each in quotes where it has a space or a quotation mark, which is then written `\"`, so that where one begins and ends reads in one way only (#1819); the commands shown for Claude Code are for reading and offer no Copy, so they are not written for a shell. An af-mcp's own arguments, such as `--allow`, are kept, or none of them where one is not text; another program's are not, nor those of an entry with an address, or in Claude Code of a `type` other than `stdio`; for Claude Desktop and Codex a `type` is not known to mean anything, and is named as any other field. With our bundle or plugin installed, only the entry beside it is taken out: one server is left. In Codex an entry takes the plugin's place, so the plugin is named only where there is no entry (AC6, seen on 24 December 2026) | The user asked not to be told to do what the application can do. An installed bundle does not replace an older entry: both run (seen with the bundle on 23 December 2026, #1465). A path to the application's own af-mcp is updated with it, a bundle is not. Not offered where af-mcp is missing or its place does not last (DI10) |
| DI17 | **Assurance Forge Connect** (chosen by the user on 24 December 2026 from three, #1621): a small program of its own, on Tauri, for a user of the web application. It carries af-mcp and shows the desktop's list of AI tools (DI16), with a button that opens the web application; it opens no case. Its packages are the release's `…-connect-setup.exe`, `…-connect.dmg` and `…-connect.deb`, and the web dialog offers the one for the user's system first, from release 0.7.0, with the rest under **Manual setup**. A newer one installed over it updates af-mcp for every tool connected, also while an agent runs it: on Windows the af-mcp in use is renamed, not refused, and deleted by the next install; uninstalled while an agent runs it, it is moved to the temporary folder, which works only within one drive, and otherwise stays with its folder. Uninstalled by the user on Windows, either program takes its own af-mcp out of the tools that start it (`--disconnect`); an update or a reinstall does not, nor does **Uninstall** chosen in the installer, which looks the same to the uninstaller: the tools then name af-mcp until it is installed again. On macOS and Linux nothing runs as a program is removed, or it runs as another user, so the user chooses **Disconnect** first. On Linux both packages put af-mcp in `/usr/bin`, so each takes the place of the other, as apt says before it does it; on Windows and macOS both can be installed, and each shows a tool the other connected as having another server, and asks before replacing it | A web page may not change a computer's settings, so something must be installed once. The other two choices: an installer with tick boxes, a page of its own to write for each system and no way back but running it again; or the desktop application, a whole second application for someone who works in the browser |
| DI9 | **Checked**: the bundle's manifest against the schema, for each system, with a check that knows the schema's keywords and refuses one it does not (`schema_problems`); the plugin against Claude Code's reference (its manifest's keys and name, `userConfig`, `.mcp.json`'s command inside the plugin and its variables, each skill's and agent's frontmatter) and against DI6, refusing a file it is not made of (`plugin_problems`); the archive read back. af-mcp's `tests/distribution.rs` lays each out, launches af-mcp as each manifest says with the client's variables put in, and checks `initialize`, `tools/list`, the folder chosen and no folder when it is unset (started in a folder of cases), the tools each lists, the pass reviewer's and the batch reviewer's tools, that both judge evidence by the prompts' words, and that every name the skill and the agent put in code is a tool, a field or a value af-mcp gives | The two formats are young and their validators are not in the workspace; the official ones agreed when run by hand (`mcpb validate`, `claude plugin validate`) |

**Tried with Claude Code** (7 December 2026). The plugin made by `cargo
xtask distribution` was loaded for one session (`claude -p --plugin-dir`),
with af-mcp given by a throwaway configuration (`--strict-mcp-config
--mcp-config`, `--allow testdata/sacm`), as a session with only the plugin
does not start a plugin's server under `--strict-mcp-config`. It listed the
skill `assurance-forge:review` and the agent `assurance-forge:pass-reviewer`.
Asked to review the top goal of `sacm_example_core_argument.sacm.xmi`, the
skill opened the case, read the packet, and started four pass reviewers, one
after another: wording (CL.5), structure (AR.6), sufficiency (SU.1 twice,
SU.2) and reasoning (LF.2), six findings in 12 turns of the main session,
142 s and $2.22. Each reviewer read the packet itself and filed from it
with af-mcp's tools under the name the dialog registers; the summary named
the packages not implemented that it could not judge, and nothing was
saved, as asked.

**Tried on the samples** (step 5, 7 December 2026;
[the live review](../testing/live-review.md)). The plugin reviewed 15
nodes of six samples in seven sessions of Claude Code on the maintainer's
subscription, with af-mcp on a file. The nodes were goals, strategies,
solutions, a goal of a second module, an away goal (refused with
AF-REVIEW-021, and reviewed at the goal it cites) and a bilingual case asked
for in Japanese. The 42 pass reviewers filed 105 findings: 100 valid, 5
partly valid and none invalid, each citing only its own pass's guidelines.
They took 15 to 27 turns, 57 s to 5 minutes and $1.03 to $2.22 a session. The
skill passed each reviewer only the node and the pass. But in three runs it
started all of a node's reviewers at once, so it now says to wait for each
(DI5), and `plugin_problems` checks that it says so. The review found that
a pass reviewer's packet lists the findings the other passes filed (#804;
now left out, MF17);
that a confidence claim's packet does not say which relationship it
qualifies (#805; now `acp_of`, V33, for one drawn as a node, and #847 for an
ACP's description); and that af-mcp on a file reads every case in English
(#806). 43 to 57% of each pass reviewer's packet is the other passes'
guidelines (#807).

**The packages tried** (#793, 7 December 2026). On Windows the NSIS
installer (22.8 MiB) installed silently into a scratch folder, for the user
alone: `af-desktop.exe`, `af-mcp.exe`, the notices, and `agents/` with the
`.mcpb` and `claude-code/`. Driven over WebView2's debugging port, the
installed application's dialog found af-mcp beside it and showed both
buttons; Show the plugin opened its folder, and Open the bundle, with no
program set for `.mcpb` on that machine, brought up Windows' Open with
while the window stayed live. The installed af-mcp answered `initialize`
and `tools/list`, and the uninstaller removed the folder. CI does the same
on a pull request that touches what the packages hold. On macOS (Apple
silicon) the `.app` (57.5 MiB) and the `.dmg` (19.2 MiB) were made, ad hoc
signed by the linker only; af-mcp is in `Contents/MacOS` and answered
`initialize`, and `agents/` is in `Contents/Resources`. Over SSH the `.dmg`
needs `CI=true`, as the Finder's layout of its window cannot be scripted
there. A translocated application was not tried.

**The Linux packages tried** (#793, 7 December 2026, CI on Ubuntu 26.04).
The `.deb` (22.2 MiB; it depends on `libwebkit2gtk-4.1-0` and `libgtk-3-0`)
installed with apt: `/usr/bin/af-desktop` and `/usr/bin/af-mcp`, and in
`/usr/lib/Assurance Forge` the notices and `agents/` with the `.mcpb` and
`claude-code/`, the plugin's af-mcp executable. Both copies of af-mcp
answered `initialize`. Started under xvfb with the sample, the installed
application opened it and said it finds af-mcp at `/usr/bin/af-mcp`, the
bundle and the plugin, in a place that lasts (DI15). dpkg's triggers took
in the MIME type: GIO saw `case.sacm` as
`application/vnd.assurance-forge.sacm+xml`, with Assurance Forge its
default application, and `gio open case.sacm` started `af-desktop` with the
file, which it opened. Purged, nothing of it was left, the MIME database
included. The AppImage (99.6 MiB), made over a square stand-in for the icon
(DI13), holds the same layout under its `usr/`; started through its
runtime, from `/tmp/.mount_…`, it opened the sample and said that its place
does not last (DI10). The dialog itself was not looked at on Linux: the
page was a placeholder.

| Left out or left open | Where it goes |
|---|---|
| Signed packages: the certificate, the keys and notarisation; the AppImage on a release (made by default since #563, published not yet; DI13); MSI, which wants a numeric version, as does a `.deb` to publish | The release plan's packages ("Packages from the Tauri bundler"), with publishing |
| Publishing: the plugin's marketplace, the bundles on a release of their own (the packages go on a draft release, above), a signed bundle (`mcpb sign`), and the plugin directory's icon: the directory asks for a square PNG of 512 to 2048 px, which `assets/icon.png` is since #563 (512 px, the bundle's icon too; the plugin's README is in `distribution/claude-code`) | A later step, with the packages |
| A packet repeats its profile's guidelines for each node (step 1's trial); each pass reviewer reads the packet again, 43 to 57% of it the other passes' guidelines (measured in step 5's live review) | #807: a packet for one pass |
| VS Code's configuration moved to `.mcp.json` and `~/.copilot/mcp-config.json` in December 2026, and `code --add-mcp` writes the older profile file | Checked with VS Code itself (#793); step 5's live review used Claude Code only |
