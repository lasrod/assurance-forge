# Assurance Forge Connect's Windows installer on a CI runner (#1621):
# installed for the user in a scratch folder, looked through, af-mcp asked
# to initialize; installed again while an agent runs that af-mcp, which goes
# on; and uninstalled. A tool's settings, Codex's in a folder of the check's
# own, still name af-mcp once a newer version has taken the place of this
# one, and no longer do once the user has uninstalled it.
#
#   windows-package-check.ps1 -Installer <setup.exe>
#
# It installs and uninstalls the program, so it is not for a developer's own
# machine.

param(
  [Parameter(Mandatory = $true)][string]$Installer
)

$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'this runs on a CI runner only: it installs the program' }
. (Join-Path $PSScriptRoot '../../af-desktop/packaging/holders.ps1')

$setup = Get-Item -LiteralPath $Installer
"$($setup.Name): $($setup.Length) bytes"
$dir = Join-Path $env:RUNNER_TEMP 'Assurance Forge Connect'
$server = Join-Path $dir 'af-mcp.exe'
$env:CODEX_HOME = Join-Path $env:RUNNER_TEMP 'af-connect-codex'
$env:CLAUDE_CONFIG_DIR = Join-Path $env:RUNNER_TEMP 'af-connect-claude'
New-Item -ItemType Directory -Force $env:CODEX_HOME, $env:CLAUDE_CONFIG_DIR | Out-Null
$settings = Join-Path $env:CODEX_HOME 'config.toml'

function Install-Connect {
  $p = Start-Process -FilePath $setup.FullName -ArgumentList '/S', "/D=$dir" -Wait -PassThru
  if ($p.ExitCode -ne 0) { throw "installer exited with $($p.ExitCode)" }
}
function Assert-Connected([bool]$Expected, [string]$When) {
  $named = [bool](Select-String -LiteralPath $settings -SimpleMatch 'mcp_servers.assurance-forge' -Quiet)
  if ($named -ne $Expected) { Get-Content -LiteralPath $settings; throw "${When}: the tool names af-mcp: $named" }
  "${When}: the tool names af-mcp: $named"
}

Install-Connect
foreach ($file in 'af-connect-app.exe', 'af-mcp.exe', 'LICENSE.md', 'THIRD-PARTY-NOTICES.md', 'THIRD-PARTY-LICENCES.txt') {
  if (-not (Test-Path -LiteralPath (Join-Path $dir $file))) { throw "$file is not installed" }
}
$init = '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"ci","version":"0"}}}'
$answer = $init | & $server
if (-not ($answer -match '"serverInfo":\{"name":"af-mcp"')) { throw 'af-mcp did not answer initialize' }
[IO.File]::WriteAllText($settings, "model = `"x`"`n`n[mcp_servers.assurance-forge]`ncommand = '$server'`n")

# Once the system has let go of the files it was given (#1230).
Wait-Released $dir
# An agent runs af-mcp: its standard input stays open, so it goes on.
$start = New-Object System.Diagnostics.ProcessStartInfo $server
$start.UseShellExecute = $false
$start.RedirectStandardInput = $true
$start.RedirectStandardOutput = $true
$agent = [System.Diagnostics.Process]::Start($start)
try {
  Install-Connect
  if ($agent.HasExited) { throw 'the af-mcp an agent ran was ended by the installer' }
  if (-not (Test-Path -LiteralPath $server)) { throw 'the installer left no af-mcp.exe' }
  if (-not (Test-Path -LiteralPath "$server.old-1")) { throw 'the af-mcp in use was not set aside' }
  Assert-Connected $true 'installed again while an agent ran af-mcp'
} finally {
  if (-not $agent.HasExited) { $agent.Kill(); $agent.WaitForExit() }
}

# Its window, as packaged.
$p = Start-Process -FilePath (Join-Path $dir 'af-connect-app.exe') -ArgumentList '--smoke' -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "af-connect-app --smoke exited with $($p.ExitCode)" }
Wait-Released $dir
# As an installer removes the version before it: in place (`_?=`).
$p = Start-Process -FilePath (Join-Path $dir 'uninstall.exe') -ArgumentList '/S', "_?=$dir" -Wait -PassThru
if ($p.ExitCode -ne 0) { Show-Holders $dir; throw "uninstaller exited with $($p.ExitCode)" }
Assert-Connected $true 'the earlier version removed by an installer'
Install-Connect
if (Test-Path -LiteralPath "$server.old-1") { throw 'the af-mcp set aside is still there' }

Wait-Released $dir
# As a user removes it, an agent running af-mcp: the uninstaller goes on
# from a copy of itself, and leaves no folder. The temporary folder is on the
# drive it is installed on, as for a user; the runner's is on another.
$env:TEMP = $env:TMP = Join-Path $env:RUNNER_TEMP 'af-connect-temp'
New-Item -ItemType Directory -Force $env:TEMP | Out-Null
$agent = [System.Diagnostics.Process]::Start($start)
try {
  Start-Process -FilePath (Join-Path $dir 'uninstall.exe') -ArgumentList '/S'
  foreach ($i in 1..60) {
    if (-not (Test-Path -LiteralPath $dir)) { break }
    Start-Sleep -Milliseconds 500
  }
  if ($agent.HasExited) { throw 'the af-mcp an agent ran was ended by the uninstaller' }
} finally {
  if (-not $agent.HasExited) { $agent.Kill(); $agent.WaitForExit() }
}
if (Test-Path -LiteralPath $dir) { Get-ChildItem -LiteralPath $dir; Show-Holders $dir; throw "the uninstaller left $dir" }
Assert-Connected $false 'uninstalled by the user'
Remove-Item -Recurse -Force $env:CODEX_HOME, $env:CLAUDE_CONFIG_DIR
# The uninstaller's own copy may still be ending in it.
Remove-Item -Recurse -Force $env:TEMP -ErrorAction SilentlyContinue
'installed, updated while in use, checked and uninstalled'
