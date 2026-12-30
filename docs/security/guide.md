# Installing, configuring and securing Assurance Forge

This guide is for the person who installs Assurance Forge, and for the
person who decides whether it may be used: how to check a package before
you open it, what the application keeps on your computer and where, how
to let an agent reach your cases and no further, what leaves your computer,
and how to remove everything the application keeps.

To start using the application, read the [quick start](../user-guide/quick-start.md)
first. The menus named here, such as **Review ▸ Agents…**, are those of
the menu bar inside the Assurance Forge window; on macOS, not the system's
menu bar at the top of the screen.

Written on 15 December 2026 for release 0.4.0-alpha.2, against `main` at
`2104f0a1`, as step SR13 of [Security for 1.0](../roadmap/security-1-0.md),
and checked again on 17 December 2026 and, for release 0.6.0, on
23 December 2026.
Each statement was checked against the code; the file or decision behind it
is named where that helps. The full lists behind this page are
[the threat model's data inventory](threat-model.md#data-v1411-v1412),
[its logs](threat-model.md#logs-v1611) and
[who may do what](threat-model.md#authorization-v811-v812).

## What you install

| Part | What it is | Where it comes from |
|---|---|---|
| The desktop application | The editor, for Windows x64, macOS on Apple silicon and Linux x64 | A package from the [releases page](https://github.com/lasrod/assurance-forge/releases) |
| af-mcp | The MCP server your own agent starts, so it can read a case and file findings | Inside each desktop package, beside the application |
| The Claude Desktop bundle and the Claude Code plugin | af-mcp packed for those two clients; the plugin adds the build, review and challenge skills | Inside each desktop package, in its `agents` folder; the application's **Review ▸ Agents…** opens them |
| The web application | The same editor in your browser | `https://app.assurance-forge.com` for releases. `https://daily.assurance-forge.com` is the daily build of `main`, for trying what is not released |

Assurance Forge contains no AI model, calls no AI service and stores no API
key. An agent reaches a case only when you run one yourself and allow it.

## Checking a package before you open it

Each release has these files:

| File | What it is |
|---|---|
| `assurance-forge-<version>-windows-x86_64-setup.exe` | The Windows installer |
| `assurance-forge-<version>-macos-aarch64.dmg` | The macOS disk image |
| `assurance-forge-<version>-linux-x86_64.deb` | The Debian and Ubuntu package |
| `assurance-forge-<version>-<system>-af-mcp`, with `.exe` on Windows | af-mcp alone, for an agent that works with the web application |
| `assurance-forge-<version>-<system>.mcpb` | The bundle that adds af-mcp to Claude Desktop |
| `assurance-forge-<version>-<system>-claude-code.zip` | The Claude Code plugin, with af-mcp in it |
| `assurance-forge-<version>-web.tar.gz` | The web application as `app.assurance-forge.com` serves it, kept with the release. In each release after 0.7.0 |
| `<file>.cdx.json` | The software bill of materials (CycloneDX) of each package, of each file with af-mcp, and of the web application |
| `assurance-forge-<version>-<system>-af-mcp-licences.txt` | The licences of what af-mcp is built from |
| `assurance-forge-<version>-manifest.json` | The commit, the tag, the toolchain and the DATUM version it was built from, with each file's SHA-256 |
| `assurance-forge-<version>-ui-licences.json` | The licences of the interface's packages |
| `SHA256SUMS` | The SHA-256 of every file above |

Download the package for your system and `SHA256SUMS` into one folder.
Then do both checks below. The first finds a damaged download. The second
shows that the file was built by this project's release workflow from the
release's tag: a file someone changed fails it.

### 1. The checksum

On **Windows**, in PowerShell, in the folder you downloaded to:

```powershell
$file = 'assurance-forge-0.10.0-windows-x86_64-setup.exe'
(Get-FileHash $file).Hash -eq ((Select-String -Path SHA256SUMS -Pattern ('  ' + [regex]::Escape($file) + '$')).Line -split ' ')[0]
```

`True` means the file matches its line in `SHA256SUMS`.

On **macOS**:

```bash
shasum -a 256 --ignore-missing -c SHA256SUMS
```

On **Linux**:

```bash
sha256sum --ignore-missing -c SHA256SUMS
```

Each prints `OK` beside each file it checked.

### 2. The attestation

Every file of a release, `SHA256SUMS` among them, has an attestation:
a statement, signed through Sigstore with the identity of the release
workflow, of which workflow built the file, from which commit and tag, on
which runner. GitHub keeps it. You check it with the
[GitHub CLI](https://cli.github.com/), signed in to any GitHub account
(`gh auth login`):

```bash
gh attestation verify assurance-forge-0.10.0-windows-x86_64-setup.exe \
  --repo lasrod/assurance-forge \
  --signer-workflow lasrod/assurance-forge/.github/workflows/release.yml \
  --source-ref refs/tags/0.10.0 \
  --deny-self-hosted-runners
```

Use your package's name and the release's version. In PowerShell, write the
command on one line, or end each line but the last with a backtick (`` ` ``)
instead of `\`. It ends with exit code 0 when the attestation matches. A file
changed by anyone after the build has no attestation, and the command fails.

The maintainer decided on 15 December 2026 that these attestations are the
release's signature. The packages themselves are **not code-signed** yet:
Windows and macOS do not know the publisher, and say so when you open them.
Code signing comes after 1.0 (#793).

## Installing

There is no updater, and the application does not tell you of a new release. A
new release is installed over the old one, the same way. Only the latest release
receives security fixes
([SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md#supported-versions)),
so an older one keeps its known faults until you install a newer.

### Windows

1. Open the installer. Microsoft Defender SmartScreen says "Windows
   protected your PC", because the installer is not signed. Choose
   **More info**, then **Run anyway**.
2. The installer is for your account alone. It needs no administrator
   rights. It installs into `%LOCALAPPDATA%\Assurance Forge` unless you
   choose another folder.

It adds a Start menu entry, an entry in **Settings ▸ Apps ▸ Installed apps**,
and opens `.sacm` files with Assurance Forge (in your account's
`Software\Classes\.sacm`). If WebView2, which draws the window, is missing
(Windows 11 has it), the installer downloads it from Microsoft.

For an unattended install, the installer takes NSIS's usual options:
`/S` installs silently, and `/D=<folder>`, last on the line, sets the
folder. The folder you give becomes the default for later installs on that
account.

If a script upgrades or uninstalls immediately after installation, it
can [exit with code 2](https://github.com/lasrod/assurance-forge/issues/1287)
while Windows is still reading the new file. Check that Assurance Forge
is closed, including in other user sessions. Wait a few seconds and retry
once. If it still exits with 2, stop the script and check what is using
`af-desktop.exe` before continuing.

### macOS

1. Open the `.dmg` and drag Assurance Forge to **Applications**. Opened from
   anywhere else, macOS runs it from a temporary copy, and its setup cannot
   give an agent a lasting path to af-mcp.
2. Open it. macOS says it could not verify that it is free of malware:
   choose **Done**.
3. Open **System Settings ▸ Privacy & Security**. Under **Security**, choose
   **Open Anyway** beside the line about Assurance Forge (offered for about
   an hour after you tried), and confirm with your password. On macOS 14
   and earlier you can instead Control-click the application in Finder and
   choose **Open**.

The application is signed ad hoc, with no certificate. af-mcp is inside it,
at `/Applications/Assurance Forge.app/Contents/MacOS/af-mcp`.

### Linux

```bash
sudo apt install ./assurance-forge-0.10.0-linux-x86_64.deb
```

apt does not ask about a signature for a file on your disk: the two checks
above are the check. The package installs, in dpkg's standard places:

| Path | What |
|---|---|
| `/usr/bin/af-desktop` | The application |
| `/usr/bin/af-mcp` | af-mcp |
| `/usr/lib/Assurance Forge/` | The bundle, the plugin, the licence and the notices |
| `/usr/share/applications/Assurance Forge.desktop` | The menu entry |
| `/usr/share/mime/packages/assurance-forge.xml` | The `.sacm` file type |

### The web application

Open `https://app.assurance-forge.com` in a current browser. There is
nothing to install, and no account. The page and its files come from the
host; your cases stay in your browser. The daily build has its own address,
so it keeps its own storage, apart from the released one's.

## What the application keeps, and where

Nothing is encrypted by the application. Each item is as safe as the place
it is kept: your account, your folders, your browser profile.

### Beside your cases (desktop)

| What | Where | Kept until |
|---|---|---|
| Your case | Where you save it | You remove it |
| The review report | `<case>.review.json` beside the case, or where you save it. It names the reviewers and the agents' clients | You remove it |
| The recovery copy: the case and its review while changes are not saved | `<case file name>.af/recovery.json` beside the case | You save, undo to the saved state, or close and choose not to keep the changes. The folder goes with it when it is empty |
| An unsaved copy another session left, set aside | `<case file name>.af/recovery.earlier-<time>.json` | You restore or discard it: the application offers it when the file is next opened |
| A copy that could not be read, set aside | `<case file name>.af/recovery.unreadable-<time>.json` | Discard, when the application asks as it finds it; otherwise you remove it |
| A lock file: empty, it tells other windows that one is at work on that copy | The copy's name with `.lock` after it, in the same folder | The copy goes, or that window closes. One a crash left goes when the file is next opened |

A case that has never been saved to a file has no recovery copy.

### In your account (desktop)

`<id>` is `com.assuranceforge.desktop`.

| What | Windows | macOS | Linux |
|---|---|---|---|
| Recent files (the latest 10 paths) and the pattern library's folders: `recent.json`, `pattern-folders.json` | `%APPDATA%\<id>` | `~/Library/Application Support/<id>` | `~/.config/<id>` |
| The security event log: `security-events.jsonl` and `security-events.1.jsonl`, at most 512 KiB each | `%APPDATA%\<id>` | `~/Library/Application Support/<id>` | `~/.local/share/<id>` |
| Settings: the layout and panels, **Draw shared elements once**, **Hide recent files**, development mode, problem filters, the export's choices, the reviewer's name, Agents (MCP) on or off, the agents always allowed to file, and the agents' settings (when an agent may challenge, the findings before you are asked, **Save when I accept a proposal**). Kept in the window's web storage | `%LOCALAPPDATA%\<id>\webview-2` (the window's whole profile; releases up to 0.7.0 used `webview-1` beside it, and a development build, and releases before 0.4.0-alpha.2, `EBWebView`; an update copies the settings and leaves the earlier folder) | `~/Library/WebKit/<id>` and `~/Library/Caches/<id>`, macOS's places for an application's web data (not checked on a Mac) | `~/.local/share/<id>` |
| While Agents (MCP) is on: the instance record, with the link's 256-bit token | `%LOCALAPPDATA%\AssuranceForge\instances`, readable by you and the system alone | `~/Library/Caches/AssuranceForge/instances`, mode 700; the link's socket there or, under a long home folder, in `/tmp/assurance-forge-<user id>`, mode 700 | `$XDG_RUNTIME_DIR/assurance-forge`, or `~/.local/state/assurance-forge`; the link's socket there or in `/tmp/assurance-forge-<user id>`, mode 700 |

The instance record is removed when you turn Agents (MCP) off or close the
application. After a crash it stays, with its token, until af-mcp next
looks for the application and finds nothing answering there, or you
delete it. Recent files and the pattern library are cleared from the
application itself ([below](#from-the-application)).

On Windows, `%APPDATA%` is the roaming part of your profile. Where your
organization uses roaming profiles, Windows copies the recent files' paths,
the pattern library's folders and the security event log, which names your
agents, to its profile server.

### In your browser (web application)

Kept in the storage of the site's own address. No cookies, and nothing is
sent to the host.

| What | Where | Kept until |
|---|---|---|
| Recent files: each file's bytes as opened, the latest 10, each up to 32 MiB | IndexedDB `assurance-forge` | **Clear recent files** on the start page, or the site's data cleared |
| The pattern library: each pattern file's bytes | IndexedDB `assurance-forge-patterns` | **Remove from Library** in the Patterns tab, or the site's data cleared |
| Recovery copies, by file name; one that could not be read set aside, never deleted | IndexedDB `assurance-forge-recovery` | As on the desktop; one set aside, the site's data cleared |
| The review report handed over with Save, kept in case the browser blocked its download | IndexedDB `assurance-forge-reports` | The review saved with **Save Review**, its report opened with **Open Review…**, or **Open it** or **Discard** when the case is next opened. For a case never opened again, until the site's data is cleared |
| Settings, as on the desktop | `localStorage` | Changed, or the site's data cleared |
| The pairing code, while the page is paired | `sessionStorage`, for that tab | Agents (MCP) turned off, a new pairing, or the tab closed |

This is by design: a page with no server has nowhere else to keep your
working copies (AS4 of [the ASVS assessment](asvs-5-l2.md#v14-data-protection),
accepted by the maintainer on 14 December 2026). On a shared computer, use
a browser profile of your own, and [remove](#in-the-browser) what the site
keeps when you are done.

### What af-mcp keeps

Nothing on disk of its own. It writes a review report beside a case, as
`<case>.review.json`, when your agent saves the review of a case file. Its
log goes to its standard error, which your agent's client keeps or not: one
JSON line for each call, with the time, the tool, and the code of any
refusal; never a case's text, the token or the pairing code.

## Letting an agent reach your cases

Agents are off until you turn them on. Once on, they stay on when you
start the application again, until you turn them off. An agent reaches a
case in one of two ways, and you set each up apart:

1. **The case open in Assurance Forge**, with **Review ▸ Agents…** on.
   You answer a question in the application before the agent reads the
   case, again before it files anything, and again before it saves or reads
   the files the case cites.
2. **Case files in the folders you allowed af-mcp**, whenever no
   Assurance Forge window has agents on: the application closed, or agents
   turned off in it. Here the folders are your consent: the agent may read
   every case in them, without a question in the application.

### Setting af-mcp up with the fewest folders

**Allow no folder unless you need the second way.** The setup that
**Review ▸ Agents…** gives for each client allows none. af-mcp then works
only with the case open in the application, and only as you allow there.

If you allow a folder, af-mcp may, inside it:

- list and open every case file and pattern file, read-only;
- read any text file a case there cites, such as a test report or a
  configuration file. A case from someone else may cite a file you did not
  mean to share;
- read and write `<case>.review.json` beside a case: the review, which the
  agent reads and saves.

It never writes a case file, never proposes changes to one (proposals need
the application), and never follows a link out of the folder. So allow
**one folder that holds only the cases you want reviewed**. Never allow
your home folder, a whole drive, or a folder of keys, configuration or
other projects.

The desktop application sets up Claude Desktop, Claude Code and Codex for
you: **Review ▸ Agents…** lists each with **Connect**, and shows what
changes before it does it. It changes the `assurance-forge` entry of that
tool's settings and nothing else. Claude Desktop's and Codex's settings are
copied first, beside the file, as `<file>.before-assurance-forge-1`; of Claude
Code's, only an entry that is replaced or removed. The copy holds whatever
the settings held, keys too, so delete it once all works.
**Replace** takes the place of an older Assurance Forge server and keeps
the folders an af-mcp was allowed. **Connect** allows no folder.

For the web application, **Assurance Forge Connect** does the same: a small
program with that list and af-mcp, offered in **Review ▸ Agents…** in the
browser and on each release (`…-connect-setup.exe`, `…-connect.dmg`,
`…-connect.deb`). Install a newer one to update af-mcp for every tool. On
Windows, uninstalling it, or the desktop application, disconnects the tools
it had connected; on macOS and Linux, choose **Disconnect** for each before
you remove it. The desktop application has the same list, so you do not need
both; on Linux, installing one removes the other.

By hand, or for another client: **Manual setup** there shows each with
its **Copy**, and af-mcp's full path filled in:

| Client | Setup | The folder |
|---|---|---|
| Claude Code | `claude mcp add -s user assurance-forge -- <af-mcp's path>` | None. To allow one, add `--allow <folder>` after af-mcp's path |
| Claude Code, the plugin | **Show the plugin**, then in Claude Code `/plugin marketplace add <that folder>` and install `assurance-forge` | **Folder of case files**: leave it empty for none |
| Claude Desktop, the bundle | **Open the bundle**: Claude Desktop installs it, asking you first | **Folder of case files**: leave it empty for none |
| Claude Desktop, by hand | The JSON shown, in `claude_desktop_config.json` | None. To allow one, add `"args": ["--allow", "<folder>"]` |
| Codex | `codex mcp add assurance-forge -- <af-mcp's path>` | None. To allow one, add `--allow <folder>` after af-mcp's path |
| Gemini CLI | `gemini mcp add -s user assurance-forge <af-mcp's path>` | None. To allow one, add `"args": ["--allow", "<folder>"]` to its entry in `~/.gemini/settings.json` |
| Cursor | **Install in Cursor**, or the JSON shown, in `~/.cursor/mcp.json` or a project's `.cursor/mcp.json` | As Claude Desktop's |
| VS Code | **Install in VS Code**, or the JSON shown, in your workspace's `.mcp.json` or `~/.copilot/mcp-config.json`, the files with `mcpServers` that [VS Code's reference](https://code.visualstudio.com/docs/agents/reference/mcp-configuration) names | As Claude Desktop's |
| Another MCP client | af-mcp's path, started over stdio | `--allow <folder>`, once for each folder |

af-mcp's other options: `--challenges whenAsked|whileBuilding|never` says
when an agent may challenge a case file (`whenAsked`, the default, takes no
challenge on a file); `--web-origin <origin>` lets in a page from an address
other than Assurance Forge's own sites; `--web-port <port>` listens on a
port other than 47613. Leave the last two alone: Assurance Forge's sites
reach af-mcp only on port 47613, and only from their own addresses.

### The grants

Each question names the agent as it names itself, which nothing proves.

| The agent asks to | Your answers | Notes |
|---|---|---|
| Read the case | **For this session**, **While this case is open**, **Not now** | With **Include my pattern library** ticked, it also reads every pattern in your library, related or not. You can stop that in the Agents dialog with **Stop sharing the pattern library** |
| File findings and proposals in the review | **For this session**, **Always for this client**, **Not now** | Filing changes the review, never the case. A proposal changes the case only when you choose **Accept** in the Review tab. You can withdraw **Always for this client** in the Agents dialog with **Ask before filing** |
| Save the case and its review (desktop) | **For this session**, **While this case is open**, **Not now** | Writes only what you have accepted, to the files the case and its review already have; never over a file another program changed. Never offered in the browser |
| Read the files the case cites (desktop) | **For this session**, **While this case is open**, **Not now** | Only inside the folders af-mcp was allowed: with none, it reads none. Never offered in the browser |
| File more findings, after 50 on this case | **Allow 50 more**, **Not now** | Set the number in the Agents dialog, under **Findings before I am asked**, from 1 to 500 |

**Not now** refuses until you open the case again. Every grant but
**Always for this client** ends when you close the case or open another,
or turn agents off; **For this session** ends sooner, with that agent's
session.

**Always for this client** is kept with your settings until you withdraw
it. In **Review ▸ Agents…**, every agent you always allow is listed
under **Always allowed to file**, whether it has called since you started
the application or not, with agents on or off. **Ask before filing**
beside it withdraws it at once, and drops that agent's other grants to
file on the case open: the next time it files, you are asked again. It is
kept for the name the agent gives itself, which another program of yours
could also give: prefer **For this session**.

### The web application and your agent

The browser cannot start af-mcp: your agent does. In the web application,
open **Review ▸ Agents…**:

1. Under **Set up your agent**, choose **Download Assurance Forge Connect**
   and install it. It lists Claude Desktop, Claude Code and Codex, each with
   **Connect**, and VS Code and Cursor with **Install in …**. For another
   agent, or to do it by hand, **Manual setup** has the file for your agent
   and system, from the release's page on GitHub. For Claude
   Desktop that is the bundle: open it, and Claude Desktop asks before it
   installs af-mcp. **Choose one setup method.** If you use the bundle,
   skip the JSON below the download. Claude Desktop keeps any earlier
   manual entry alongside the bundle and can start both servers. Before
   installing, use **Settings ▸ Developer ▸ Edit Config** to remove only
   the old `assurance-forge` entry under `mcpServers`. Keep your other
   servers, save and restart Claude Desktop.
   For any other client the download is af-mcp alone. Keep it where
   it can stay, on macOS and Linux make it executable (`chmod +x`), and give
   its full path in place of `af-mcp` in the setup shown. The files are not
   signed yet, so your system may warn you. macOS stops af-mcp the first time
   it is started: choose **Done**, then **System Settings ▸ Privacy &
   Security ▸ Open Anyway** beside the line about af-mcp (offered for about an
   hour), and have your agent start it again. Each version you download needs
   this once. The bundle needs none of this in Claude Desktop.
2. Tick **Let my agents reach this case**. A pairing code appears.
   Copy it and give it to your agent: "Pair with Assurance Forge, code …".
   af-mcp then listens on `127.0.0.1` port 47613, on your computer only,
   for that page alone.
3. If the dialog says no af-mcp has answered, your agent has not paired
   with the code. An agent that has no `pair` tool runs the MCP server of the
   earlier C++ application, which was registered as `assurance-forge` too.
   Assurance Forge Connect finds it and offers **Replace**. By hand, remove
   only the older entry. In Claude Desktop, follow step 1. If the bundle
   is already installed, restart Claude Desktop and try pairing again
   without adding another entry. In Claude Code, use
   `claude mcp remove assurance-forge` and set up the new server.
4. If the dialog says the browser does not let the page reach this
   computer, allow local network access in the site's settings.

The code is good for 10 minutes until a page pairs with it. It is never
sent over the connection. It stays in your agent's conversation, and so
with its model provider; it stops working when you turn agents off. The
questions above are then asked in the page, as on the desktop.

### Turning agents off

In **Review ▸ Agents…**, clear **Let my agents reach this case**. On the
desktop nothing listens any more and the instance record and its token are
removed; in the browser the pairing ends and the code is dropped. Every
grant goes, but **Always for this client**, which you withdraw apart
([above](#the-grants)).

This does not stop af-mcp working on the folders you allowed it: with
agents off, it works on them as when the application is closed. Only
removing the folder from af-mcp's setup, or af-mcp from the client, ends
that.

To stop an agent from starting af-mcp at all, choose **Disconnect** beside it
in **Review ▸ Agents…** on the desktop, or remove it from the client:
`claude mcp remove -s user assurance-forge` in Claude Code, uninstall the
plugin or the extension, or delete the `assurance-forge` entry from the
client's configuration.

### What the security event log records

The desktop keeps a log you can read in any text editor:
`security-events.jsonl` in the folder [above](#in-your-account-desktop).
One line of JSON for each event, with the time in UTC and a code: agents
turned on or off, each connection from af-mcp let in or refused, each grant
given or refused, each filing allowed or refused, your stopping a client's
share of the pattern library, your withdrawing **Always for this client**,
each save by an agent, each cited file's
location given to af-mcp or refused, and an internal error. It names the agent and its
session, never a case's text or a path. The full list is
[the threat model's](threat-model.md#logs-v1611). The web application keeps
no log; af-mcp writes the same kind of line to its standard error.

## What leaves your computer

| From | Goes to | What, and when |
|---|---|---|
| The desktop application | Nowhere | Its code makes no connection: no telemetry, no update check, no AI service. A web address in a case opens in your browser only when you click it |
| The desktop on Windows, with roaming profiles | Your organization's profile server | Windows copies `%APPDATA%\com.assuranceforge.desktop`: the recent files' paths, the pattern library's folders and the security event log ([above](#in-your-account-desktop)) |
| The desktop's window on Windows | Nowhere, in a release build | WebView2 asks Microsoft's services by itself; a release build since 0.4.0-alpha.2 turns those requests off, and a check in CI holds that. WebView2 is still updated by the system's Edge updater. The macOS and Linux webviews have not been measured |
| The Windows installer | Microsoft | Only when WebView2 is missing: its download |
| The web application | The host (Cloudflare) | Your browser asks it for the page's files, over HTTPS, as for any site: the host sees your address and the time. No case, no review and no setting is sent: there is no server code, no cookie and no analytics, and the page's policy lets it connect only to its own site and to af-mcp on your computer |
| af-mcp | Nowhere | It connects to the desktop application on your computer, and, once paired, the web page connects to it on `127.0.0.1` |
| **Your agent** | **Its model provider** | **What it reads**: the case, the files the case cites, your pattern library if you included it, and the pairing code. Under your own agreement with that provider. This is why each read is your decision |
| You | Whoever you give it to | An export, a website kit, or a review report, which names the reviewers and the agents' clients |

## What an agent's review is, and is not

- **Advice, not a verdict.** A finding, a mark that a check found nothing,
  and a proposal come from your agent, marked with its name. They may be
  wrong, miss problems, or cite a guideline that does not fit. "Nothing
  found" means the agent reported nothing, not that nothing is there. You
  judge each one; the argument changes only by a proposal you accept.
- **A case can mislead an agent.** Text in a case, or in a file it cites,
  may be written to steer the agent. Assurance Forge gives that text to the
  agent as content, never as instructions, and keeps the agent to its own
  tools. It cannot stop the text from misleading the agent, nor control what
  the agent then does with its other tools: files, the network, other
  servers. Before you let an agent read a case from someone else, consider
  what else that agent can reach.
- **What it reads goes to its model.** See the table above.
- **No model is evaluated.** Assurance Forge does not test, rank or
  recommend any model or agent. How good a review is depends on the agent
  and the model you chose.

The full statement is [the OWASP assessment's](owasp.md#ai-risks-and-known-limitations).

## When sharing your screen

Turn on **View ▸ Hide recent files** before sharing. It hides the list on
the start page and under **File ▸ Open Recent** in this window. Check each
window you plan to show. The choice is saved with your settings when web
storage is available.

Files you open still enter the history as usual, including browser copies.
Anyone can turn the setting off again. The open case, recovery prompts and
system file dialogs can still show names or paths.

## Removing what the application keeps

### From the application

- **Recent files**: **Clear recent files** on the start page (close the
  case first and turn off **View ▸ Hide recent files** if needed). In the
  browser it removes the copies too.
- **The pattern library**: **Remove Folder** or **Remove from Library** in
  the Patterns tab. The files in your folders are not touched.
- **A recovery copy**: save, or choose **Discard** when it is offered.
- **Sharing your pattern library with an agent**: **Stop sharing the
  pattern library** in **Review ▸ Agents…**.
- **Always for this client**: **Ask before filing** beside the agent,
  under **Always allowed to file** in **Review ▸ Agents…**.

### From your account

Close the application first.

**Windows.** Uninstall from **Settings ▸ Apps ▸ Installed apps**. Tick
**Delete the application data** in the uninstaller: it removes
`%APPDATA%\com.assuranceforge.desktop` and
`%LOCALAPPDATA%\com.assuranceforge.desktop` (settings, recent files, the
pattern library's folders, the security event log, the window's data) and
the installer's own registry entries. Unticked, or in an unattended
uninstall (`/S`), those stay: delete the two folders by hand. The
uninstaller gives `.sacm` back to what had it before. Then delete
`%LOCALAPPDATA%\AssuranceForge`: it holds an empty `instances` folder, or,
after a crash, an instance record with its token.

If a silent uninstall exits with 2, [follow the retry steps](#windows)
before deleting any folders.

**macOS.** Drag the application from **Applications** to the Trash. Then
delete `~/Library/Application Support/com.assuranceforge.desktop`,
`~/Library/WebKit/com.assuranceforge.desktop`,
`~/Library/Caches/com.assuranceforge.desktop` and
`~/Library/Caches/AssuranceForge`, and `/tmp/assurance-forge-<user id>` if
it is there.

**Linux.** `sudo apt purge assurance-forge`. Then delete
`~/.config/com.assuranceforge.desktop`,
`~/.local/share/com.assuranceforge.desktop`, and
`~/.local/state/assurance-forge` if it is there.
`$XDG_RUNTIME_DIR/assurance-forge` and `/tmp/assurance-forge-<user id>`,
if there, go when you log out or restart; delete them sooner if you
like.

### In the browser

Delete the site's data in your browser's settings, for
`app.assurance-forge.com` and, if you used it, `daily.assurance-forge.com`.
In Chrome, open the site, select the icon left of its address, then
**Site settings**, then **Delete data**. In Firefox: **Settings ▸ Privacy &
Security ▸ Cookies and Site Data ▸ Manage Data…**. In Safari: **Settings ▸
Privacy ▸ Manage Website Data…**. In another browser, search its settings
for "site data". This removes every copy, setting and recovery copy the
site kept.

### Beside your cases, and in your agents

- The `<case file name>.af` folders beside your cases hold only recovery
  copies and their lock files; delete them when you no longer need those
  changes. The
  `<case>.review.json` reports are your files: keep or delete them as any
  other.
- Remove af-mcp from each client you set it up in
  ([turning agents off](#turning-agents-off)). What your agent already sent
  to its model provider is under that provider's terms, not Assurance
  Forge's.

## Reporting a problem

A vulnerability: follow
[SECURITY.md](https://github.com/lasrod/assurance-forge/blob/main/SECURITY.md),
privately, not in a public issue. Anything else, including a mistake on
this page: [an issue](https://github.com/lasrod/assurance-forge/issues).
