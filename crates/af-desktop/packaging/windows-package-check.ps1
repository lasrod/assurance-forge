# The Windows installer on a CI runner (#793, DI11): installed for the user
# in a scratch folder, af-mcp, the bundle and the plugin looked for there,
# af-mcp asked to initialize, and uninstalled. CI's Desktop package
# (Windows) job runs it on the package of a pull request, and the Release
# workflow on the installer it releases.
#
#   windows-package-check.ps1 -Installer <setup.exe>
#
# It installs and uninstalls the application, so it is not for a
# developer's own machine.

param(
  [Parameter(Mandatory = $true)][string]$Installer
)

$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'this runs on a CI runner only: it installs the application' }
. (Join-Path $PSScriptRoot 'holders.ps1')

# Not $installer: PowerShell's names ignore case, and the [string]
# parameter would turn the file back into its path.
$setup = Get-Item -LiteralPath $Installer
"$($setup.Name): $($setup.Length) bytes"
$dir = Join-Path $env:RUNNER_TEMP 'Assurance Forge'
$p = Start-Process -FilePath $setup.FullName -ArgumentList '/S', "/D=$dir" -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "installer exited with $($p.ExitCode)" }
foreach ($file in 'af-desktop.exe', 'af-mcp.exe', 'agents/claude-code/.claude-plugin/marketplace.json', 'agents/claude-code/plugins/assurance-forge/server/af-mcp.exe') {
  if (-not (Test-Path (Join-Path $dir $file))) { throw "$file is not installed" }
}
if (-not (Get-ChildItem (Join-Path $dir 'agents/*.mcpb'))) { throw 'no bundle installed' }
$init = '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"ci","version":"0"}}}'
$answer = $init | & (Join-Path $dir 'af-mcp.exe') --allow (Join-Path $env:GITHUB_WORKSPACE 'testdata/sacm')
$answer | Select-Object -First 1
if (-not ($answer -match '"serverInfo":\{"name":"af-mcp"')) { throw 'af-mcp did not answer initialize' }
# As a user would: once the system has let go of the file it was given (#1230).
Wait-Released (Join-Path $dir 'af-desktop.exe') $dir
# In place (`_?=`): the wait covers the uninstall, not a copy of it.
$p = Start-Process -FilePath (Join-Path $dir 'uninstall.exe') -ArgumentList '/S', "_?=$dir" -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "uninstaller exited with $($p.ExitCode)" }
if (Test-Path (Join-Path $dir 'af-desktop.exe')) { throw 'the uninstaller left af-desktop.exe' }
Remove-Item -Recurse -Force $dir
'installed, checked and uninstalled'
