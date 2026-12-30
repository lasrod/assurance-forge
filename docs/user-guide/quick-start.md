# Quick start

From download to a case reviewed by your own agent, in five steps.
Assurance Forge is in beta: keep copies of the cases you open with it.

## 1. Download

Open the [latest release](https://github.com/lasrod/assurance-forge/releases/latest)
and download, into one folder, the package for your computer and
`SHA256SUMS`:

| Computer | Package |
|---|---|
| Windows x64 | `assurance-forge-<version>-windows-x86_64-setup.exe` |
| macOS on Apple silicon | `assurance-forge-<version>-macos-aarch64.dmg` |
| Linux x64, Debian or Ubuntu | `assurance-forge-<version>-linux-x86_64.deb` |

Or use the beta in your browser, with nothing to install, at
<https://app.assurance-forge.com>. To connect an agent there, open
**Review ▸ Agents…**, which offers the file your agent needs for your
system ([the steps](../security/guide.md#the-web-application-and-your-agent)).
Skip to [your first case](#4-your-first-case) if you use the browser.

## 2. Check

Check that the file is the one the project built. On Windows, in
PowerShell, in the download folder (with your file's name):

```powershell
$file = 'assurance-forge-0.10.0-windows-x86_64-setup.exe'
(Get-FileHash $file).Hash -eq ((Select-String -Path SHA256SUMS -Pattern ('  ' + [regex]::Escape($file) + '$')).Line -split ' ')[0]
```

It prints `True`. On macOS, `shasum -a 256 --ignore-missing -c SHA256SUMS`;
on Linux, `sha256sum --ignore-missing -c SHA256SUMS`: each prints `OK`.
The [installation guide](../security/guide.md#checking-a-package-before-you-open-it)
also shows how to check where it was built, with `gh attestation verify`.

## 3. Install and open

The packages are not code-signed yet, so your system warns you.

- **Windows.** Open the installer. When SmartScreen says "Windows protected
  your PC", choose **More info**, then **Run anyway**. It installs for your
  account alone, with no administrator rights.
- **macOS.** Drag Assurance Forge from the `.dmg` to **Applications**, then
  open it. When macOS says it could not verify it, choose **Done**, then
  **System Settings ▸ Privacy & Security ▸ Open Anyway**, and confirm.
- **Linux.** `sudo apt install ./assurance-forge-<version>-linux-x86_64.deb`,
  then open Assurance Forge from your applications menu.

## 4. Your first case

The start page offers, among others:

- **Explore an example** opens a sample case, to look around.
- **Connect an AI agent…** shows how to set up your own agent, such as
  Claude Code. No AI model is built in.
- **New case** starts with one goal, G1. **File ▸ Save** writes a
  `.sacm` file. On the desktop you choose where it goes. The browser
  downloads it.
- **Open a file…** opens a SACM 2.3 file you have.
  In the browser you can also drop the file on the diagram, start page,
  menu bar or status bar.

**Sharing your screen?** Before you share, turn on **View ▸ Hide recent
files** and close your case. The start page and **File ▸ Open Recent** now
hide the list. Try **Explore an example** for your walkthrough. Stop sharing
before turning the setting off to see your files again.

[Your first case](first-case.md) builds a small one step by step, in about
ten minutes. In short: select an element to read and edit its text, and
right-click one to add elements under it.

Save a new case early. On the desktop, after the first save, the
application keeps unsaved changes in a `<file>.af` folder beside the
case. In the browser, **open the downloaded file** to enable recovery.
The browser keeps recovery copies in site storage, keyed by file name.
Give each case a distinct file name before opening it.

## 5. Connect your agent

Assurance Forge has no AI of its own and holds no API key. It works with an
agent you already run, such as Claude Code or Claude Desktop, through af-mcp.
The menus are those in the Assurance Forge window (on macOS, not the menu
bar at the top of the screen).

1. Choose **Review ▸ Agents…** and tick **Let my agents reach this
   case**.
2. **In the browser**, follow the
   [web setup steps](../security/guide.md#the-web-application-and-your-agent).
   Ask your agent to pair with the code shown in this tab before you
   request a review.

   **In the desktop application**, under **Set up your agent**, choose
   **Connect** beside Claude Desktop,
   Claude Code or Codex. You see what changes before it is done. For VS
   Code and Cursor, **Install in …** opens the client, which asks you
   before it adds af-mcp. For any other agent, **Manual setup** has the
   text to copy. Do it once, then start a new session of your agent, or
   restart Claude Desktop, so it finds af-mcp.
3. Right-click an element and choose **Ask an agent to review…**. Choose
   what to review and **Ask**. In the strip that appears, choose **Copy the
   request for your agent**, and paste it into your agent.
4. Assurance Forge asks you before the agent reads the case, and again
   before it files findings. Answer **For this session** to try it.
5. The findings appear in the Review tab. After reviewing each element,
   the agent is asked to propose fixes it can support from what it read.
   A finding that needs more evidence or a decision should say what is
   missing. A proposal changes the case only when you choose **Accept**.
   To skip proposals, add “findings only” to the request you send the agent.

What your agent reads, it sends to its own model provider. Before you let
an agent read a case, read
[what an agent's review is, and is not](../security/guide.md#what-an-agents-review-is-and-is-not).
To stop, clear **Let my agents reach this case**.

## Next

[Your first case](first-case.md) builds a case from its first claim.
[Installing, configuring and securing Assurance Forge](../security/guide.md)
says what the application keeps and where, how to give af-mcp the fewest
folders, what leaves your computer, and how to remove everything.
