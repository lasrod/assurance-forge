# The `.sacm` association through install and uninstall cycles of the NSIS
# package (#824), on a machine with nothing of ours installed: CI's Desktop
# package (Windows) job. It writes to HKCU\Software\Classes\.sacm and installs
# the application for the user, so it is not for a developer's own machine.
#
#   pwsh association-cycle.ps1 <installer.exe>
#
# (a) no `.sacm` key: install, uninstall; no key is left.
# (b) a default set first: install, uninstall; that default alone is left.
# (c) installed twice, then uninstalled: as (a).
# (d) a default set first, installed twice, then uninstalled: as (b).

param([Parameter(Mandatory)] [string] $Installer)

$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'this runs on a CI runner only: it installs the application and writes to HKCU' }
$key = 'HKCU:\Software\Classes\.sacm'
$class = 'SACM assurance case'
$backup = "${class}_backup"
$classKey = "HKCU:\Software\Classes\$class"
$dir = Join-Path $env:RUNNER_TEMP 'af-association-cycle'

function Show-Key([string] $when) {
    Write-Host "-- $when"
    if (Test-Path $key) {
        & reg.exe query 'HKCU\Software\Classes\.sacm' /s | Write-Host
    } else {
        Write-Host '(no .sacm key)'
    }
}

function Invoke-Checked([string] $file, [string[]] $arguments) {
    $p = Start-Process -FilePath $file -ArgumentList $arguments -Wait -PassThru
    if ($p.ExitCode -ne 0) { throw "$file exited with $($p.ExitCode)" }
}

function Install-Package {
    Invoke-Checked $Installer @('/S', "/D=$dir")
}

function Uninstall-Package {
    # `_?=` runs the uninstaller in place, so the wait covers the uninstall
    # itself rather than a copy started in the temporary folder.
    Invoke-Checked (Join-Path $dir 'uninstall.exe') @('/S', "_?=$dir")
    Remove-Item -Recurse -Force $dir -ErrorAction SilentlyContinue
}

function Assert-Installed([string] $case) {
    Show-Key "$case, installed"
    $default = (Get-Item $key).GetValue('')
    if ($default -ne $class) { throw "${case}: .sacm points at '$default', not '$class'" }
    if (-not (Test-Path $classKey)) { throw "${case}: the class '$class' is not registered" }
}

function Assert-NoKey([string] $case) {
    Show-Key "$case, uninstalled"
    if (Test-Path $key) { throw "${case}: the .sacm key is left behind" }
    if (Test-Path $classKey) { throw "${case}: the class '$class' is left behind" }
}

function Assert-OnlyDefault([string] $case, [string] $expected) {
    Show-Key "$case, uninstalled"
    if (-not (Test-Path $key)) { throw "${case}: the .sacm key is gone" }
    $k = Get-Item $key
    $default = $k.GetValue('')
    if ($default -ne $expected) { throw "${case}: the default is '$default', not '$expected'" }
    $names = @($k.GetValueNames() | Where-Object { $_ -ne '' })
    if ($names.Count -ne 0) { throw "${case}: values left behind: $($names -join ', ')" }
    if ($k.SubKeyCount -ne 0) { throw "${case}: subkeys left behind" }
    if (Test-Path $classKey) { throw "${case}: the class '$class' is left behind" }
}

if (Test-Path $key) { Show-Key 'before'; throw 'this machine already has a .sacm key' }
if (Test-Path $classKey) { throw "this machine already has the class '$class'" }

Write-Host "(a) no .sacm key"
Install-Package
Assert-Installed '(a)'
if ((Get-Item $key).GetValue($backup) -ne '') { throw "(a): the backup is not empty" }
Uninstall-Package
Assert-NoKey '(a)'

Write-Host "(b) a default set first"
$dummy = 'af.ci.dummy'
New-Item -Path $key -Force | Out-Null
Set-ItemProperty -Path $key -Name '(default)' -Value $dummy
Show-Key '(b), before'
Install-Package
Assert-Installed '(b)'
if ((Get-Item $key).GetValue($backup) -ne $dummy) { throw "(b): the backup is not the earlier default" }
Uninstall-Package
Assert-OnlyDefault '(b)' $dummy
Remove-Item -Path $key -Recurse -Force

Write-Host "(d) a default set first, installed twice"
New-Item -Path $key -Force | Out-Null
Set-ItemProperty -Path $key -Name '(default)' -Value $dummy
Install-Package
Install-Package
Assert-Installed '(d)'
if ((Get-Item $key).GetValue($backup) -ne $dummy) { throw "(d): the second install lost the earlier default" }
Uninstall-Package
Assert-OnlyDefault '(d)' $dummy
Remove-Item -Path $key -Recurse -Force

Write-Host "(c) installed twice"
Install-Package
Install-Package
Assert-Installed '(c)'
$kept = (Get-Item $key).GetValue($backup)
if ($kept -ne '') { throw "(c): the second install made the backup '$kept'" }
Uninstall-Package
Assert-NoKey '(c)'

Write-Host 'the .sacm association cycles leave the registry as they found it'
