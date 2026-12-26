<#
.SYNOPSIS
Registers the nightly test run as a Windows scheduled task, or removes it
(docs/testing/nightly.md).

.DESCRIPTION
The task runs scripts\nightly\run.ps1 of the nightly checkout daily at -At
(02:00), as the current user, only while that user is logged on (a locked
session counts): no password is stored. "Whether the user is logged on or
not" would need either the password stored with the task or an S4U logon,
and an S4U logon cannot read the Windows credential store, where `gh` keeps
its sign-in, so a failed run could not open its issue.

It wakes the computer to run where the power plan allows wake timers, stops
a run after four hours, and does not start a run while one is running. A
start missed while the computer was off is not made up later, unless
-CatchUp is given: a full run takes the machine for hours.

The checkout is cloned first if it is not there. Run it again to change the
time; -Unregister removes the task.
#>
[CmdletBinding()]
param(
    [string]$At = '02:00',
    [string]$Checkout = 'C:\development\af-nightly',
    [string]$Repository = 'lasrod/assurance-forge',
    [string]$TaskName = 'Assurance Forge nightly',
    # Extra arguments for run.ps1, e.g. '-Skip deny'.
    [string]$RunArguments = '',
    [switch]$CatchUp,
    [switch]$Unregister
)

$ErrorActionPreference = 'Stop'

if ($Unregister) {
    if (Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue) {
        Unregister-ScheduledTask -TaskName $TaskName -Confirm:$false
        Write-Host "Removed the task '$TaskName'. The checkout ($Checkout) and the reports stay; delete them by hand if you wish."
    } else {
        Write-Host "No task '$TaskName' is registered."
    }
    exit 0
}

if (-not (Test-Path (Join-Path $Checkout '.git'))) {
    Write-Host "Cloning $Repository into $Checkout (the nightly run's own checkout)"
    & git clone "https://github.com/$Repository.git" $Checkout
    if ($LASTEXITCODE -ne 0) { throw "git clone exited $LASTEXITCODE" }
    # run.ps1 resets and cleans a checkout these scripts made, and no other.
    Set-Content -Encoding ASCII (Join-Path $Checkout '.git\af-nightly') 'Made by scripts/nightly/register.ps1; run.ps1 resets and cleans it.'
}
if (-not (Test-Path -LiteralPath (Join-Path $Checkout '.git\af-nightly'))) {
    throw "These scripts did not make $Checkout, so run.ps1 would refuse it. Give another -Checkout, or, if it holds nothing of yours, delete it."
}
$script = Join-Path $Checkout 'scripts\nightly\run.ps1'
if (-not (Test-Path $script)) {
    # Until the scripts are on main, the checkout's main has none: the first
    # run's reset brings them, so point at the path they will have.
    Write-Warning "$script is not there yet: it comes with the first reset to a branch that has it (run.ps1 -Ref <branch> once, by hand)."
}

$user = "$env:USERDOMAIN\$env:USERNAME"
$arguments = "-NoProfile -NonInteractive -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$script`" -Checkout `"$Checkout`" -Repository $Repository $RunArguments".Trim()
# Windows PowerShell 5.1 runs the night, as run.ps1 is written for it: named
# by its own path, since under PowerShell 7 $PSHOME has no powershell.exe and
# the task would name a program that is not there.
$windowsPowerShell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
$action = New-ScheduledTaskAction -Execute $windowsPowerShell -Argument $arguments -WorkingDirectory $Checkout
$trigger = New-ScheduledTaskTrigger -Daily -At $At
$principal = New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive -RunLevel Limited
$settings = New-ScheduledTaskSettingsSet `
    -WakeToRun `
    -ExecutionTimeLimit (New-TimeSpan -Hours 4) `
    -MultipleInstances IgnoreNew `
    -Priority 7 `
    -StartWhenAvailable:$CatchUp
$task = New-ScheduledTask -Action $action -Trigger $trigger -Principal $principal -Settings $settings `
    -Description 'Assurance Forge: the nightly test run (docs/testing/nightly.md). Reports in C:\development\af-nightly-reports.'
Register-ScheduledTask -TaskName $TaskName -InputObject $task -Force | Out-Null
$next = (Get-ScheduledTaskInfo -TaskName $TaskName).NextRunTime

Write-Host "Registered '$TaskName': daily at $At as $user, only while logged on (no password stored), waking the computer, stopped after 4 hours."
Write-Host "Next run:          $next (not on battery power: plug the computer in for the night)"
Write-Host "Check it:          Get-ScheduledTaskInfo -TaskName '$TaskName'   (LastRunTime, LastTaskResult 0 when the run passed)"
Write-Host "Run it now:        Start-ScheduledTask -TaskName '$TaskName'"
Write-Host "Remove it:         powershell -File scripts\nightly\register.ps1 -Unregister"
