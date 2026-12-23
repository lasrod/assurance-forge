<#
.SYNOPSIS
The full test run of Assurance Forge, by hand on the maintainer's own Windows
machine (docs/testing/nightly.md). What runs each night is GitHub's
.github/workflows/nightly.yml; before a release, -BeforeRelease runs what
GitHub cannot.

.DESCRIPTION
Resets a checkout of its own to origin/<Ref>, then runs: rustfmt, clippy, the
workspace's tests (af-mcp's stdio tests among them), the pure crates built for
WebAssembly, cargo-deny, `pnpm --dir ui verify` (the WebAssembly core, the
interface's checks, the browser tests in Chromium, Firefox and WebKit, the
captures, the browser timings and the layout gallery), the timings
checked against the responsiveness budgets, a real agent (Claude Code, headless)
reviewing one node over af-mcp, and an OWASP ZAP baseline scan of the
production web build. Each step has a time limit, and a failed step does not
stop the steps that do not need it.

One report folder per run under -Reports, the last -Keep kept. On a failure
it opens a GitHub issue labelled `nightly` with a text-only summary, or
comments on the one already open; after a failure, a green run comments that
it passed. It never closes an issue.

Windows PowerShell 5.1 runs it, as Task Scheduler starts it: this file is
ASCII, and every file it writes is UTF-8 without a BOM.

.PARAMETER DryRun
Print the plan and check what the run needs. Builds and runs nothing.

.PARAMETER BeforeRelease
Only what GitHub does not run: the browser's timings against their budgets,
and a real agent's review. The browser tests, which CI runs, are left out.

.PARAMETER TaskName
The scheduled task the dry run reports, named as register.ps1 -TaskName
named it. Read only: the run never registers or changes a task.
#>
[CmdletBinding()]
param(
    [switch]$DryRun,
    # The checkout the run resets and builds. Never the working checkout.
    [string]$Checkout = 'C:\development\af-nightly',
    # Cargo's build folder, outside the checkout so a reset keeps it.
    [string]$TargetDir = 'C:\development\af-nightly-target',
    # One folder per run is made here.
    [string]$Reports = 'C:\development\af-nightly-reports',
    # The branch of origin to test.
    [string]$Ref = 'main',
    [string]$Repository = 'lasrod/assurance-forge',
    [int]$Jobs = 4,
    [int]$Workers = 2,
    [int]$Keep = 14,
    [string]$AgentModel = 'sonnet',
    [string]$AgentBudgetUsd = '2',
    # Steps not to run, by name, e.g. -Skip zap,agent.
    [string[]]$Skip = @(),
    [switch]$BeforeRelease,
    # Write the report, but open and comment on no issue.
    [switch]$NoIssue,
    # The scheduled task -DryRun reports, as register.ps1 -TaskName names it.
    [string]$TaskName = 'Assurance Forge nightly',
    # Set when this script starts the checkout's own copy of itself.
    [switch]$Relaunched,
    [string]$RunDir = '',
    [string]$StartedAt = ''
)

$ErrorActionPreference = 'Continue'
Set-StrictMode -Version 2
$Skip = @($Skip | ForEach-Object { $_ -split ',' } | Where-Object { $_ } | ForEach-Object { $_.Trim() })
if ($BeforeRelease) { $Skip += @('fmt', 'clippy', 'test', 'wasm32', 'deny', 'web-build', 'zap') }
$VerifyOptions = if ($BeforeRelease) { ' --quick' } else { '' }

$E2ePort = 4194
$CapturePort = 4195
$ZapPort = 4196
$ZapImage = 'ghcr.io/zaproxy/zaproxy:stable'
$ZapContainer = 'af-nightly-zap'
$ExpectMs = 15000
$TestMs = 60000
$MinFreeGb = 20
$TotalMinutes = 220
# A relaunched run keeps the first one's start, so the time limit is the whole run's.
$Started = if ($StartedAt) { [datetime]::Parse($StartedAt, [System.Globalization.CultureInfo]::InvariantCulture, [System.Globalization.DateTimeStyles]::RoundtripKind) } else { Get-Date }
$Deadline = $Started.AddMinutes($TotalMinutes)
# Taken before the reset: the task runs the checkout's own copy, which the
# reset may replace under this run.
$ScriptHash = (Get-FileHash $PSCommandPath).Hash
$Utf8 = New-Object System.Text.UTF8Encoding($false)

# ===== Small helpers =====

function Write-Utf8([string]$Path, [string]$Text) {
    [System.IO.File]::WriteAllText($Path, $Text, $Utf8)
}

function Write-Log([string]$Line) {
    $stamped = '{0} {1}' -f (Get-Date -Format 'HH:mm:ss'), $Line
    Write-Host $stamped
    if ($script:RunDir -and (Test-Path $script:RunDir)) {
        [System.IO.File]::AppendAllText((Join-Path $script:RunDir 'nightly.log'), "$stamped`r`n", $Utf8)
    }
}

# A native command's exit code and standard output, its errors discarded.
function Get-Native([string]$File, [string[]]$Arguments) {
    $old = $ErrorActionPreference
    $ErrorActionPreference = 'SilentlyContinue'
    try {
        $output = & $File @Arguments 2>$null
        return @{ Code = $LASTEXITCODE; Out = (@($output) -join "`n").Trim() }
    } catch {
        return @{ Code = -1; Out = '' }
    } finally {
        $ErrorActionPreference = $old
    }
}

function Test-Tool([string]$Name) {
    return [bool](Get-Command $Name -ErrorAction SilentlyContinue)
}

function Get-FreeGb([string]$Path) {
    $drive = [System.IO.Path]::GetPathRoot([System.IO.Path]::GetFullPath($Path))
    $info = New-Object System.IO.DriveInfo($drive)
    return [math]::Round($info.AvailableFreeSpace / 1GB, 1)
}

function Read-Lines([string]$Path) {
    if (-not (Test-Path $Path)) { return @() }
    $esc = [string][char]27
    return @([System.IO.File]::ReadAllLines($Path, [System.Text.Encoding]::UTF8) | ForEach-Object { $_ -replace ($esc + '\[[0-9;?]*[A-Za-z]'), '' })
}

function Get-Tail([string]$Path, [int]$Count = 40) {
    # Node's warnings say nothing about the failure.
    $noise = '(DeprecationWarning|ExperimentalWarning|Warning: The .NO_COLOR. env|^\(Use `node --trace|Some chunks are larger than|dynamic import\(\) to code-split|manualChunks|chunkSizeWarningLimit)'
    $lines = @(Read-Lines $Path | Where-Object { $_.Trim() -ne '' -and $_ -notmatch $noise })
    if ($lines.Count -le $Count) { return $lines }
    return $lines[($lines.Count - $Count)..($lines.Count - 1)]
}

# Runs a command line under cmd.exe, its output and errors into one log,
# within a time limit; a command still running then is stopped with its
# children. Returns the exit code, or $null when it was stopped.
function Invoke-Logged([string]$CommandLine, [string]$Log, [double]$Minutes, [string]$Directory) {
    Write-Utf8 $Log ("> $CommandLine`r`n")
    # In parentheses, so every command of an `&&` chain goes to the log.
    $arguments = '/d /s /c "(' + $CommandLine + ') >> "' + $Log + '" 2>&1"'
    $process = Start-Process -FilePath $env:ComSpec -ArgumentList $arguments -WorkingDirectory $Directory -NoNewWindow -PassThru
    $null = $process.Handle
    if (-not $process.WaitForExit([int]($Minutes * 60 * 1000))) {
        $null = Get-Native 'taskkill' @('/PID', "$($process.Id)", '/T', '/F')
        [System.IO.File]::AppendAllText($Log, "`r`n[nightly] stopped after $Minutes minutes`r`n", $Utf8)
        return $null
    }
    return $process.ExitCode
}

# Text that leaves the machine: paths under the user's profile and the
# run's folders shortened, any line naming the private design system left
# out, and no GitHub closing keyword.
function Protect-Text([string]$Text) {
    $result = $Text
    # The longer first: the checkout's path begins the others' by default.
    $pairs = @(
        @($TargetDir, '<target>'),
        @($Reports, '<reports>'),
        @($Checkout, '<checkout>'),
        @($env:USERPROFILE, '~')
    )
    foreach ($pair in $pairs) {
        if (-not $pair[0]) { continue }
        foreach ($form in @($pair[0], ($pair[0] -replace '\\', '/'))) {
            $result = [regex]::Replace($result, [regex]::Escape($form), $pair[1], 'IgnoreCase')
        }
    }
    $result = [regex]::Replace($result, '(?i)\b(close[sd]?|fix(e[sd])?|resolve[sd]?)(\s+)#(\d+)', '${1}${3}number ${4}')
    return $result
}

function Protect-Tail([string[]]$Lines) {
    return @($Lines | ForEach-Object {
            Protect-Text $_
        })
}

# ===== The steps =====

$AfMcp = Join-Path $TargetDir 'debug\af-mcp.exe'

function New-Step($Name, $Title, $Minutes, $Needs, $Command, $Summarize, $Script, $When) {
    return [pscustomobject]@{
        Name = $Name; Title = $Title; Minutes = $Minutes; Needs = @($Needs)
        Command = $Command; Summarize = $Summarize; Script = $Script; When = $When
    }
}

function Get-Steps {
    return @(
        (New-Step 'ui-install' 'Interface dependencies and browsers' 30 @() `
            "pnpm --dir ui install --frozen-lockfile && pnpm --dir ui exec playwright install chromium firefox webkit" $null $null $null),
        (New-Step 'fmt' 'cargo fmt --check' 10 @() 'cargo fmt --all -- --check' $null $null $null),
        (New-Step 'clippy' 'cargo clippy -D warnings' 60 @() 'cargo clippy --workspace --all-targets -- -D warnings' { param($log) Get-ClippySummary $log } $null $null),
        (New-Step 'test' 'cargo test --workspace (af-mcp stdio included)' 90 @() "cargo test --workspace -- --test-threads=$Jobs" { param($log) Get-TestSummary $log } $null $null),
        (New-Step 'wasm32' 'Pure crates for wasm32-unknown-unknown' 30 @() "cargo build -p af-wasm -p af-export-wasm --target wasm32-unknown-unknown" $null $null $null),
        (New-Step 'deny' 'cargo deny check' 15 @() 'cargo deny check' { param($log) Get-DenySummary $log } $null `
            { if (-not (Test-Tool 'cargo-deny')) { 'not run: cargo-deny is not installed (cargo install --locked cargo-deny)' } }),
        (New-Step 'verify' 'pnpm --dir ui verify (wasm, check, e2e x3, generated cases, captures and timings, gallery)' 150 @('ui-install') `
            ('pnpm --dir ui verify' + $VerifyOptions + ' --out "' + (Join-Path $RunDir 'verify') + '"') $null $null $null),
        (New-Step 'budgets' 'Responsiveness budgets: verify''s timings, each a median of 3' 2 @() `
            ('node ui/scripts/budgets.mjs "' + (Join-Path $RunDir 'verify') + '" --out "' + (Join-Path $RunDir 'budgets.md') + '"') `
            { param($log) Get-BudgetSummary $log } $null `
            { if (-not (Test-Path (Join-Path (Join-Path $RunDir 'verify') 'report.json'))) { 'not run: verify wrote no report' } }),
        (New-Step 'af-mcp' 'af-mcp built' 15 @() 'cargo build -p af-mcp' $null $null $null),
        (New-Step 'agent' 'A real agent reviews one node over af-mcp' 25 @('af-mcp') `
            ('node scripts/nightly/agent-run.mjs --af-mcp "' + $AfMcp + '" --out "' + (Join-Path $RunDir 'agent') + '" --model ' + $AgentModel + ' --budget-usd ' + $AgentBudgetUsd) `
            { param($log) Get-AgentSummary } $null `
            { if (-not (Test-Tool 'claude')) { 'not run: Claude Code (claude) is not installed' } }),
        (New-Step 'web-build' 'Production web build' 20 @('ui-install') 'pnpm --dir ui wasm && pnpm --dir ui build' $null $null $null),
        (New-Step 'zap' 'OWASP ZAP baseline of the web build' 40 @('web-build') $null $null { Invoke-Zap } `
            { if (-not (Test-Tool 'docker')) { 'not run: no Docker, so no ZAP (docs/testing/nightly.md says how to install it)' } })
    )
}

function Get-TestSummary([string]$Log) {
    $passed = 0; $failed = 0; $ignored = 0
    foreach ($line in (Read-Lines $Log)) {
        if ($line -match 'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored') {
            $passed += [int]$Matches[1]; $failed += [int]$Matches[2]; $ignored += [int]$Matches[3]
        }
    }
    $failing = @(Read-Lines $Log | Where-Object { $_ -match '^test (.+) \.\.\. FAILED$' } | ForEach-Object { $_ -replace '^test (.+) \.\.\. FAILED$', '$1' })
    $detail = "$passed passed, $failed failed, $ignored ignored"
    if ($failing.Count -gt 0) { $detail += '; failing: ' + (($failing | Select-Object -First 10) -join ', ') }
    return $detail
}

function Get-ClippySummary([string]$Log) {
    $errors = @(Read-Lines $Log | Where-Object { $_ -match '^error(\[|:)' }).Count
    return "$errors error line(s)"
}

function Get-DenySummary([string]$Log) {
    $lines = @(Read-Lines $Log | Where-Object { $_ -match '^(advisories|bans|licenses|sources) (ok|FAILED)' })
    return ($lines -join ', ')
}

# The budget row's one line: the counts, and which regressed (over newly, worse
# than the baseline, not measured).
function Get-BudgetSummary([string]$Log) {
    $line = @(Read-Lines $Log | Where-Object { $_ -match '^budgets: ' } | Select-Object -Last 1)
    if ($line.Count -eq 0) { return 'no summary in the log' }
    return ($line[0] -replace '^budgets: ', '')
}

function Get-AgentSummary {
    $path = Join-Path $RunDir 'agent\result.json'
    if (-not (Test-Path $path)) { return 'no result.json' }
    $agent = [System.IO.File]::ReadAllText($path, [System.Text.Encoding]::UTF8) | ConvertFrom-Json
    $passes = @($agent.passes | ForEach-Object {
            $name = if ($_.pass) { $_.pass } else { '(one pass)' }
            if ($_.marked) { "$name nothing found" } else { "$name $($_.findings) finding(s)" }
        }) -join ', '
    return "$($agent.case) $($agent.node), $($agent.model): $($agent.turns) turns, $($agent.seconds) s, cost $($agent.costUsd) USD; $passes"
}

function Invoke-Zap {
    $log = Join-Path $LogDir 'zap.log'
    $zapDir = Join-Path $RunDir 'zap'
    New-Item -ItemType Directory -Force $zapDir | Out-Null
    Write-Utf8 $log ''
    $left = { [int]($Deadline - (Get-Date)).TotalMinutes }
    if ((& $left) -lt 20) { return @{ Result = 'failed'; Detail = 'not run: under 20 minutes of the run left' } }
    $startedDocker = $false
    if ((Get-Native 'docker' @('info', '--format', '{{.ServerVersion}}')).Code -ne 0) {
        Write-Log 'zap: Docker is not running; starting Docker Desktop'
        $code = Invoke-Logged 'docker desktop start' (Join-Path $LogDir 'zap-docker-start.log') 6 $Checkout
        $dockerWait = (Get-Date).AddMinutes(4)
        while ((Get-Date) -lt $dockerWait -and (Get-Native 'docker' @('info', '--format', '{{.ServerVersion}}')).Code -ne 0) { Start-Sleep -Seconds 5 }
        if ((Get-Native 'docker' @('info', '--format', '{{.ServerVersion}}')).Code -ne 0) {
            # Docker is installed, so a scan was due: an engine that does not start fails the step.
            return @{ Result = 'failed'; Detail = "not run: Docker is installed but its engine did not start (docker desktop start exited $code)" }
        }
        $startedDocker = $true
    }
    $preview = $null
    try {
        $previewLog = Join-Path $zapDir 'preview.log'
        # With the hosting's headers (deploy/web/_headers, SD16, #562), as
        # the deployment sends them, so ZAP's header warnings are about them.
        $previewArgs = '/d /s /c "set AF_PREVIEW_HEADERS=1&& pnpm --dir ui exec vite preview --outDir dist --port ' + $ZapPort + ' --strictPort --host 127.0.0.1 > "' + $previewLog + '" 2>&1"'
        $preview = Start-Process -FilePath $env:ComSpec -ArgumentList $previewArgs -WorkingDirectory $Checkout -NoNewWindow -PassThru
        $up = $false
        for ($i = 0; $i -lt 60 -and -not $up; $i++) {
            Start-Sleep -Seconds 1
            try { $up = (Invoke-WebRequest -UseBasicParsing -TimeoutSec 2 "http://127.0.0.1:$ZapPort/").StatusCode -eq 200 } catch { $up = $false }
        }
        if (-not $up) { return @{ Result = 'failed'; Detail = 'the production build was not served (zap/preview.log)' } }
        if ((& $left) -lt 5) { return @{ Result = 'failed'; Detail = 'not run: the run ran out of time' } }
        $null = Invoke-Logged "docker pull $ZapImage" (Join-Path $LogDir 'zap-pull.log') ([math]::Min(20, (& $left) - 3)) $Checkout
        if ((& $left) -lt 3) { return @{ Result = 'failed'; Detail = 'not run: the run ran out of time' } }
        # The container reaches the preview on the host by a name under
        # .localhost, which Vite's preview lets in (it refuses other hosts).
        # Named, so a scan stopped at its limit is removed with its container,
        # which killing the Docker client alone would leave running.
        $null = Get-Native 'docker' @('rm', '-f', $ZapContainer)
        # The header rules the preview's headers answer FAIL, not WARN
        # (zap-rules.tsv, SD16): ZAP reads its rules from its work folder.
        Copy-Item (Join-Path $Checkout 'scripts\nightly\zap-rules.tsv') (Join-Path $zapDir 'zap-rules.tsv')
        # -silent: no requests of ZAP's own. Its add-on update at the start
        # has no time limit, and on a slow connection it never ended (#1473).
        $command = 'docker run --rm --name ' + $ZapContainer + ' --add-host af-nightly.localhost:host-gateway -v "' + $zapDir + ':/zap/wrk:rw" ' + $ZapImage +
            ' zap-baseline.py -t http://af-nightly.localhost:' + $ZapPort + '/ -c zap-rules.tsv -J zap.json -w zap.md -r zap.html -z -silent'
        $minutes = [math]::Max(1, [math]::Min(10, (& $left)))
        $code = Invoke-Logged $command $log $minutes $Checkout
        $alerts = @()
        $jsonPath = Join-Path $zapDir 'zap.json'
        if (Test-Path $jsonPath) {
            $zap = [System.IO.File]::ReadAllText($jsonPath, [System.Text.Encoding]::UTF8) | ConvertFrom-Json
            foreach ($site in @($zap.site)) { foreach ($alert in @($site.alerts)) { if ($alert) { $alerts += $alert } } }
        }
        $risks = @{ '3' = 'high'; '2' = 'medium'; '1' = 'low'; '0' = 'informational' }
        $counts = @($alerts | Group-Object riskcode | Sort-Object Name -Descending | ForEach-Object { "$($_.Count) $($risks[[string]$_.Name])" }) -join ', '
        $names = @($alerts | Where-Object { [int]$_.riskcode -ge 1 } | ForEach-Object { "$($_.alert) [$($_.pluginid)]" }) -join '; '
        $detail = "alerts: $(if ($counts) { $counts } else { 'none' })"
        if ($names) { $detail += "; low and above: $names" }
        # zap-baseline.py: 0 passed, 1 a FAIL rule hit, 2 WARN rules only, 3 it could not scan.
        if ($null -eq $code) { return @{ Result = 'failed'; Detail = 'stopped at its time limit' } }
        if ($code -eq 0) { return @{ Result = 'passed'; Detail = $detail } }
        if ($code -eq 2) { return @{ Result = 'warned'; Detail = "ZAP warnings, no failure; $detail" } }
        if ($code -eq 1) { return @{ Result = 'failed'; Detail = "ZAP failures; $detail" } }
        return @{ Result = 'failed'; Detail = "ZAP exited $code (it could not scan); $detail" }
    } finally {
        $null = Get-Native 'docker' @('rm', '-f', $ZapContainer)
        if ($preview) { $null = Get-Native 'taskkill' @('/PID', "$($preview.Id)", '/T', '/F') }
        if ($startedDocker) { $null = Invoke-Logged 'docker desktop stop' (Join-Path $LogDir 'zap-docker-stop.log') 3 $Checkout }
    }
}

# ===== The dry run =====

# Whether a task starts this script: register.ps1's runs scripts\nightly\run.ps1.
function Test-StartsNightly($Task) {
    foreach ($action in @($Task.Actions)) {
        $arguments = @($action.CimInstanceProperties | Where-Object { $_.Name -eq 'Arguments' } | ForEach-Object { $_.Value }) -join ' '
        if ($arguments -match 'scripts\\nightly\\run\.ps1') { return $true }
    }
    return $false
}

# The scheduled task, read only: -TaskName's, or else one that starts this
# script under another name, and when it runs next and how it ended last.
function Get-Schedule {
    # Every task listed and compared by name: -TaskName would take the name
    # as a wildcard pattern.
    $tasks = @(Get-ScheduledTask -ErrorAction SilentlyContinue)
    $task = $tasks | Where-Object { $_.TaskName -eq $TaskName } | Select-Object -First 1
    $named = ''
    if (-not $task) {
        $task = $tasks | Where-Object { Test-StartsNightly $_ } | Select-Object -First 1
        if ($task) { $named = " (not '$TaskName': -TaskName names it)" }
    }
    if (-not $task) { return "not registered as '$TaskName', nor under another name: nothing runs each night (scripts\nightly\register.ps1)" }
    $line = "'$($task.TaskName)'$named registered ($($task.State))"
    $info = Get-ScheduledTaskInfo -InputObject $task -ErrorAction SilentlyContinue
    if ($info) {
        if ($info.NextRunTime) { $line += ", next run $($info.NextRunTime.ToString('yyyy-MM-dd HH:mm'))" }
        $result = [int64]$info.LastTaskResult
        $last = if ($info.LastRunTime) { "last run $($info.LastRunTime.ToString('yyyy-MM-dd HH:mm'))" } else { 'last run' }
        # The run's own exit codes, or Task Scheduler's: 0x41303 has not yet
        # run, 0x41301 running, 0x41306 stopped (at its 4 hours, or by hand).
        $line += switch ($result) {
            0 { ", $last passed" }
            1 { ", $last failed" }
            267011 { ', never run' }
            267009 { ", running now (started $($info.LastRunTime.ToString('yyyy-MM-dd HH:mm')))" }
            267014 { ", $last stopped before it ended" }
            default { ", $last ended 0x$('{0:X}' -f ($result -band 0xFFFFFFFF))" }
        }
    }
    return $line
}

function Show-Plan {
    $script:RunDir = Join-Path $Reports '<date>-<time>-<sha>'
    Write-Host "Assurance Forge nightly run: the plan (dry run; nothing is built or run)"
    Write-Host ''
    Write-Host "Checkout   $Checkout (reset to origin/$Ref; never the working checkout)"
    Write-Host "Target     $TargetDir (CARGO_TARGET_DIR)"
    Write-Host "Reports    $Reports\<date>-<time>-<sha>, the last $Keep kept"
    Write-Host "Schedule   $(Get-Schedule)"
    Write-Host "Limits     priority BelowNormal, CARGO_BUILD_JOBS=$Jobs, --test-threads=$Jobs, Playwright workers $Workers, waits $($ExpectMs / 1000) s, tests $($TestMs / 1000) s; ports $E2ePort (and $($E2ePort + 13), its headers server), $CapturePort, $ZapPort; $TotalMinutes minutes in all"
    Write-Host ''
    Write-Host 'Steps'
    $cloneLine = if (Test-Path (Join-Path $Checkout '.git')) { 'git fetch' } else { "git clone https://github.com/$Repository.git, then git fetch" }
    Write-Host ("  {0,-11} {1,4} min  {2}" -f 'checkout', 15, "$cloneLine; checkout --detach origin/$Ref; clean -ffdx (but ui/node_modules); the SCCG submodule")
    foreach ($step in (Get-Steps)) {
        $what = if ($step.Command) { $step.Command } else { $step.Title }
        $skipped = if ($Skip -contains $step.Name) { ' [skipped by -Skip]' } else { '' }
        Write-Host ("  {0,-11} {1,4} min  {2}{3}" -f $step.Name, $step.Minutes, $what, $skipped)
    }
    Write-Host ("  {0,-11} {1,4}      {2}" -f 'report', '', 'summary.md, summary.json, logs; on a failure a `nightly` issue (or a comment on the open one), text only')
    Write-Host ''
    Write-Host 'Prerequisites'
    $script:missing = 0
    function Show-Check([string]$Name, [bool]$Ok, [string]$Detail, [bool]$Blocking = $true) {
        $mark = if ($Ok) { 'ok     ' } elseif ($Blocking) { 'MISSING' } else { 'absent ' }
        Write-Host ("  {0} {1,-22} {2}" -f $mark, $Name, $Detail)
        if (-not $Ok -and $Blocking) { $script:missing++ }
    }
    foreach ($tool in @('git', 'cargo', 'rustup', 'node', 'pnpm', 'wasm-pack', 'gh')) {
        $ok = Test-Tool $tool
        $version = if ($ok) { (Get-Native $tool @('--version')).Out -split "`n" | Select-Object -First 1 } else { 'not on PATH' }
        Show-Check $tool $ok $version
    }
    $targets = (Get-Native 'rustup' @('target', 'list', '--installed')).Out
    $wasmOk = $targets -match 'wasm32-unknown-unknown'
    Show-Check 'wasm32 target' $wasmOk $(if ($wasmOk) { 'installed' } else { 'rustup target add wasm32-unknown-unknown' })
    $deny = Test-Tool 'cargo-deny'
    Show-Check 'cargo-deny' $deny $(if ($deny) { (Get-Native 'cargo-deny' @('--version')).Out } else { 'the deny step is skipped' }) $false
    $claude = Test-Tool 'claude'
    $claudeDetail = 'the agent step is skipped'
    if ($claude) {
        $auth = (Get-Native 'claude' @('auth', 'status')).Out
        $signedIn = $auth -match '"loggedIn":\s*true'
        $claudeDetail = "$((Get-Native 'claude' @('--version')).Out); $(if ($signedIn) { 'signed in' } else { 'NOT signed in' })"
        $claude = $signedIn
    }
    Show-Check 'claude' $claude $claudeDetail $false
    $ghAuth = (Get-Native 'gh' @('auth', 'status')).Code -eq 0
    Show-Check 'gh auth' $ghAuth $(if ($ghAuth) { 'signed in' } else { 'gh auth login: no issue can be opened' })
    $docker = Test-Tool 'docker'
    $dockerDetail = 'no ZAP: install Docker Desktop, or the zap step is skipped'
    if ($docker) {
        $daemon = (Get-Native 'docker' @('info', '--format', '{{.ServerVersion}}'))
        $desktop = (Get-Native 'docker' @('desktop', 'version')).Code -eq 0
        $dockerDetail = if ($daemon.Code -eq 0) { "engine $($daemon.Out) running" } elseif ($desktop) { 'installed, not running now: the run starts Docker Desktop and stops it after' } else { 'installed, not running, and no `docker desktop` command to start it' }
        $image = (Get-Native 'docker' @('image', 'inspect', $ZapImage, '--format', '{{.Id}}')).Code -eq 0
        if ($daemon.Code -eq 0 -and -not $image) { $dockerDetail += "; $ZapImage not pulled yet (the first run pulls it)" }
    }
    Show-Check 'docker (for ZAP)' $docker $dockerDetail $false
    $freeAt = if (Test-Path $Checkout) { $Checkout } else { Split-Path $Checkout -Parent }
    $free = Get-FreeGb $freeAt
    Show-Check 'disk space' ($free -gt $MinFreeGb) "$free GB free on $([System.IO.Path]::GetPathRoot($freeAt)) (needs more than $MinFreeGb)"
    $checkoutState = if (Test-Path (Join-Path $Checkout '.git')) { 'exists; ' + (Get-Native 'git' @('-C', $Checkout, 'log', '-1', '--format=%h %s')).Out } else { 'absent: the first run clones it' }
    Show-Check 'checkout' $true $checkoutState
    foreach ($port in @($E2ePort, ($E2ePort + 13), $CapturePort, $ZapPort)) {
        $held = @(Get-NetTCPConnection -LocalPort $port -State Listen -ErrorAction SilentlyContinue).Count -gt 0
        Show-Check "port $port" (-not $held) $(if ($held) { 'held by another process now' } else { 'free' })
    }
    Write-Host ''
    if ($script:missing -gt 0) { Write-Host "$($script:missing) prerequisite(s) missing."; return 1 }
    Write-Host 'Everything the run needs is here.'
    return 0
}

# ===== The run =====

if ($DryRun) {
    $code = Show-Plan
    exit $code
}

(Get-Process -Id $PID).PriorityClass = 'BelowNormal'

$mutex = $null
if (-not $Relaunched) {
    $mutex = New-Object System.Threading.Mutex($false, 'Local\AssuranceForgeNightly')
    if (-not $mutex.WaitOne(0)) {
        Write-Host 'Another nightly run is running: not starting a second.'
        exit 3
    }
}

$env:CARGO_TARGET_DIR = $TargetDir
$env:CARGO_BUILD_JOBS = "$Jobs"
$env:CARGO_TERM_COLOR = 'never'
$env:FORCE_COLOR = '0'
$env:AF_E2E_WORKERS = "$Workers"
$env:AF_E2E_PORT = "$E2ePort"
$env:AF_CAPTURE_PORT = "$CapturePort"
# The browser tests' waits and test time, longer than CI's: a night shares
# the machine with whatever else runs on it, and has no retries (#1183).
$env:AF_E2E_EXPECT_TIMEOUT = "$ExpectMs"
$env:AF_E2E_TEST_TIMEOUT = "$TestMs"

$Results = New-Object System.Collections.ArrayList

if (-not $Relaunched) {
    New-Item -ItemType Directory -Force $Reports | Out-Null
    $script:RunDir = Join-Path $Reports ((Get-Date -Format 'yyyy-MM-dd-HHmm') + '-pending')
    New-Item -ItemType Directory -Force (Join-Path $RunDir 'logs') | Out-Null
    $LogDir = Join-Path $RunDir 'logs'
    Write-Log "nightly run of origin/$Ref in $Checkout"

    $free = Get-FreeGb (Split-Path $Checkout -Parent)
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    $checkoutLog = Join-Path $LogDir 'checkout.log'
    if ($free -le $MinFreeGb) {
        $checkoutOutcome = @{ Result = 'failed'; Detail = "only $free GB free; the run needs more than $MinFreeGb" }
    } else {
        $code = 0
        if (-not (Test-Path (Join-Path $Checkout '.git'))) {
            $code = Invoke-Logged "git clone https://github.com/$Repository.git `"$Checkout`"" (Join-Path $LogDir 'clone.log') 15 (Split-Path $Checkout -Parent)
        }
        if ($code -eq 0) {
            $code = Invoke-Logged ("git fetch --prune origin && git checkout --force --detach origin/$Ref && git clean -ffdx -e ui/node_modules && " +
                'git submodule update --init --force external/safety-case-core-guidelines') $checkoutLog 15 $Checkout
        }
        $checkoutOutcome = if ($code -eq 0) { @{ Result = 'passed'; Detail = (Get-Native 'git' @('-C', $Checkout, 'log', '-1', '--format=%h %s')).Out } } else { @{ Result = 'failed'; Detail = "git exited $code" } }
    }
    $null = $Results.Add([pscustomobject]@{ Name = 'checkout'; Title = "Reset to origin/$Ref"; Result = $checkoutOutcome.Result; Seconds = [int]$watch.Elapsed.TotalSeconds; Detail = $checkoutOutcome.Detail; Log = 'logs/checkout.log' })

    $sha = if ($checkoutOutcome.Result -eq 'passed') { (Get-Native 'git' @('-C', $Checkout, 'rev-parse', 'HEAD')).Out } else { 'unknown' }
    $named = Join-Path $Reports ((Split-Path $RunDir -Leaf) -replace '-pending$', ('-' + $sha.Substring(0, [math]::Min(8, $sha.Length))))
    if (-not (Test-Path $named)) {
        Rename-Item $RunDir $named
        $script:RunDir = $named
        $LogDir = Join-Path $RunDir 'logs'
    }

    # The checkout's own copy of this script runs the rest, so each night
    # runs the steps of the commit it tests. PowerShell has read this file
    # whole, so the reset does not change the run already going.
    $fresh = Join-Path $Checkout 'scripts\nightly\run.ps1'
    if ($checkoutOutcome.Result -eq 'passed' -and (Test-Path $fresh) -and ((Get-FileHash $fresh).Hash -ne $ScriptHash)) {
        Write-Utf8 (Join-Path $RunDir 'checkout.json') ($Results | ConvertTo-Json -Depth 4)
        Write-Log 'running the checkout''s own copy of this script'
        $passOn = @('-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', $fresh, '-Relaunched', '-RunDir', $RunDir, '-StartedAt', $Started.ToString('o'))
        foreach ($key in $PSBoundParameters.Keys) {
            if ($key -in @('Relaunched', 'RunDir', 'StartedAt', 'DryRun', 'TaskName')) { continue }
            $value = $PSBoundParameters[$key]
            if ($value -is [switch]) { if ($value) { $passOn += "-$key" } }
            elseif ($value -is [array]) { $passOn += "-$key"; $passOn += ($value -join ',') }
            else { $passOn += "-$key"; $passOn += "$value" }
        }
        # Windows PowerShell 5.1 by its own path: $PSHOME has no powershell.exe
        # when a run by hand was started from PowerShell 7.
        & (Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe') @passOn
        $code = $LASTEXITCODE
        if ($mutex) { $mutex.ReleaseMutex() }
        exit $code
    }
} else {
    $LogDir = Join-Path $RunDir 'logs'
    $saved = Join-Path $RunDir 'checkout.json'
    if (Test-Path $saved) {
        foreach ($row in @([System.IO.File]::ReadAllText($saved, [System.Text.Encoding]::UTF8) | ConvertFrom-Json)) { $null = $Results.Add($row) }
    }
    $sha = (Get-Native 'git' @('-C', $Checkout, 'rev-parse', 'HEAD')).Out
}

$checkoutPassed = @($Results | Where-Object { $_.Name -eq 'checkout' -and $_.Result -eq 'passed' }).Count -gt 0

foreach ($step in (Get-Steps)) {
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    $logName = "logs/$($step.Name).log"
    $log = Join-Path $LogDir "$($step.Name).log"
    $outcome = $null
    $blocked = @($step.Needs | Where-Object { $need = $_; -not @($Results | Where-Object { $_.Name -eq $need -and $_.Result -in @('passed', 'warned') }).Count })
    $reason = if ($step.When) { & $step.When } else { $null }
    if (-not $checkoutPassed) { $outcome = @{ Result = 'skipped'; Detail = 'not run: the checkout failed' } }
    elseif ($Skip -contains $step.Name) { $outcome = @{ Result = 'skipped'; Detail = 'not run: -Skip' } }
    elseif ($blocked.Count -gt 0) { $outcome = @{ Result = 'skipped'; Detail = "not run: $($blocked -join ', ') did not pass" } }
    elseif ($reason) { $outcome = @{ Result = 'skipped'; Detail = $reason } }
    # A check not run for want of time is a failure: the night did not check it.
    elseif ((Get-Date) -ge $Deadline) { $outcome = @{ Result = 'failed'; Detail = 'not run: the run is out of time' } }
    if (-not $outcome) {
        Write-Log "$($step.Name): $($step.Title)"
        try {
            if ($step.Script) {
                $outcome = & $step.Script
            } else {
                $minutes = [math]::Max(1, [math]::Min($step.Minutes, [int]($Deadline - (Get-Date)).TotalMinutes))
                $code = Invoke-Logged $step.Command $log $minutes $Checkout
                $detail = if ($step.Summarize) { & $step.Summarize $log } else { '' }
                if ($null -eq $code) { $outcome = @{ Result = 'failed'; Detail = "stopped at its limit of $minutes minutes. $detail".Trim() } }
                elseif ($code -ne 0) { $outcome = @{ Result = 'failed'; Detail = "exited $code. $detail".Trim() } }
                else { $outcome = @{ Result = 'passed'; Detail = $detail } }
            }
        } catch {
            $outcome = @{ Result = 'failed'; Detail = "the step threw: $($_.Exception.Message)" }
        }
        if ($step.Name -eq 'ui-install') {
            # The checkout keeps these two as committed, whatever a step wrote into them.
            $null = Invoke-Logged 'git checkout -- ui/package.json ui/pnpm-lock.yaml' (Join-Path $LogDir 'ui-restore.log') 2 $Checkout
        }
        Write-Log "$($step.Name): $($outcome.Result) $($outcome.Detail)"
    }
    $null = $Results.Add([pscustomobject]@{
            Name = $step.Name; Title = $step.Title; Result = $outcome.Result; Seconds = [int]$watch.Elapsed.TotalSeconds
            Detail = $outcome.Detail; Log = $(if (Test-Path $log) { $logName } else { '' })
        })
    # Verify's own checks, each a row of the summary.
    if ($step.Name -eq 'verify' -and (Test-Path (Join-Path $RunDir 'verify\report.json'))) {
        $verify = [System.IO.File]::ReadAllText((Join-Path $RunDir 'verify\report.json'), [System.Text.Encoding]::UTF8) | ConvertFrom-Json
        foreach ($check in @($verify.checks)) {
            $null = $Results.Add([pscustomobject]@{
                    Name = 'verify: ' + $check.name; Title = $check.name; Result = $(if ($check.ok) { 'passed' } else { 'failed' }); Seconds = [int]$check.seconds
                    Detail = [string]$check.summary; Log = 'verify/' + ($check.log -replace '\\', '/')
                })
        }
    }
}

# ===== The report =====

$failed = @($Results | Where-Object { $_.Result -eq 'failed' })
$overall = if ($failed.Count -eq 0) { 'passed' } else { 'failed' }
$shortSha = if ($sha.Length -ge 8) { $sha.Substring(0, 8) } else { $sha }
$date = $Started.ToString('yyyy-MM-dd')
$minutesAll = [int]((Get-Date) - $Started).TotalMinutes

function Get-Table([bool]$Public) {
    $rows = @('| Step | Result | Time | Detail |', '|---|---|--:|---|')
    foreach ($row in $Results) {
        $result = if ($row.Result -eq 'failed') { '**failed**' } else { $row.Result }
        $detail = ([string]$row.Detail) -replace '\|', '/' -replace "`r?`n", ' '
        if ($Public) {
            $detail = Protect-Text $detail
        }
        elseif ($row.Log) { $detail = "$detail [log]($($row.Log))".Trim() }
        $rows += "| $($row.Name) | $result | $([math]::Round($row.Seconds / 60.0, 1)) min | $detail |"
    }
    return $rows
}

function Get-Failures([bool]$Public) {
    $lines = @()
    foreach ($row in $failed) {
        if (-not $row.Log) { continue }
        # verify's own failing checks give their tails; its log would repeat them.
        if ($row.Name -eq 'verify' -and @($failed | Where-Object { $_.Name -like 'verify: *' }).Count -gt 0) { continue }
        $path = Join-Path $RunDir ($row.Log -replace '/', '\')
        $tail = @(Get-Tail $path 40)
        if ($tail.Count -eq 0) { continue }
        if ($Public) { $tail = Protect-Tail $tail }
        $lines += "### $($row.Name): the last lines of its log", '', '```text'
        $lines += $tail
        $lines += '```', ''
    }
    return $lines
}

$md = @("# Nightly run $(if ($overall -eq 'passed') { 'passed' } else { 'FAILED' })", '',
    "$($Started.ToString('yyyy-MM-dd HH:mm')) . ``$shortSha`` (origin/$Ref) . $minutesAll min", '')
$md += Get-Table $false
$md += ''
if ($failed.Count -gt 0) { $md += '## Failures', ''; $md += Get-Failures $false }
$md += '## Where things are', '',
    '- `nightly.log`: what the run did, step by step',
    '- `logs/`: each step''s output',
    '- `verify/report.md` and `verify/index.html`: the verification report, with screenshots',
    '- `budgets.md`: the browser''s timings beside the responsiveness budgets',
    '- `agent/`: the agent''s transcript (`transcript.jsonl`), its result and the review it saved',
    '- `zap/`: ZAP''s report (`zap.html`, `zap.md`, `zap.json`)', ''
Write-Utf8 (Join-Path $RunDir 'summary.md') ($md -join "`r`n")
Write-Utf8 (Join-Path $RunDir 'summary.json') (@{ result = $overall; sha = $sha; ref = $Ref; started = $Started.ToString('o'); minutes = $minutesAll; steps = $Results } | ConvertTo-Json -Depth 5)
Write-Log "the run $overall; $(Join-Path $RunDir 'summary.md')"

# ===== GitHub: text only =====

$lastPath = Join-Path $Reports 'last-result.json'
$previous = $null
if (Test-Path $lastPath) { try { $previous = [System.IO.File]::ReadAllText($lastPath, [System.Text.Encoding]::UTF8) | ConvertFrom-Json } catch { $previous = $null } }

if (-not $NoIssue) {
    $open = Get-Native 'gh' @('issue', 'list', '--repo', $Repository, '--label', 'nightly', '--state', 'open', '--limit', '1', '--json', 'number', '--jq', '.[].number')
    $number = if ($open.Code -eq 0 -and $open.Out -match '^\d+') { $Matches[0] } else { '' }
    $bodyPath = Join-Path $RunDir 'issue-body.md'
    if ($overall -eq 'failed') {
        $body = @()
        if ($number) { $body += "Failed again on $date at ``$shortSha`` (origin/$Ref).", '' }
        else { $body += "The local nightly run ([docs/testing/nightly.md](https://github.com/$Repository/blob/main/docs/testing/nightly.md)) failed on $date at ``$shortSha`` (origin/$Ref).", '' }
        $body += Get-Table $true
        $body += ''
        $body += Get-Failures $true
        $body += 'The full report stays on the machine that ran it. This text is the summary alone: no screenshots and nothing of the private design system.'
        $text = ($body -join "`n")
        if ($text.Length -gt 60000) { $text = $text.Substring(0, 60000) + "`n`n(cut short)" }
        Write-Utf8 $bodyPath $text
        if ($number) {
            $posted = Get-Native 'gh' @('issue', 'comment', $number, '--repo', $Repository, '--body-file', $bodyPath)
            Write-Log "commented on issue #$number (gh exited $($posted.Code))"
        } else {
            $null = Get-Native 'gh' @('label', 'create', 'nightly', '--repo', $Repository, '--color', 'B60205', '--description', 'The local nightly test run', '--force')
            $posted = Get-Native 'gh' @('issue', 'create', '--repo', $Repository, '--title', "Nightly run failed on $date ($shortSha)", '--label', 'nightly', '--body-file', $bodyPath)
            Write-Log "opened an issue: $($posted.Out) (gh exited $($posted.Code))"
        }
    } elseif ($number -and $previous -and $previous.result -eq 'failed') {
        $body = @("The nightly run passed on $date at ``$shortSha`` (origin/$Ref). Not closed by the run: close it once the cause is understood.", '')
        $body += Get-Table $true
        Write-Utf8 $bodyPath ($body -join "`n")
        $posted = Get-Native 'gh' @('issue', 'comment', $number, '--repo', $Repository, '--body-file', $bodyPath)
        Write-Log "commented on issue #$number that the run passed (gh exited $($posted.Code))"
    }
}

Write-Utf8 $lastPath (@{ result = $overall; sha = $sha; date = $Started.ToString('o'); folder = (Split-Path $RunDir -Leaf) } | ConvertTo-Json)

# ===== The last runs kept =====

$runs = @(Get-ChildItem -Directory $Reports | Where-Object { $_.Name -match '^\d{4}-\d{2}-\d{2}-\d{4}-' } | Sort-Object Name -Descending)
if ($runs.Count -gt $Keep) {
    foreach ($old in $runs[$Keep..($runs.Count - 1)]) {
        Remove-Item -Recurse -Force $old.FullName -ErrorAction SilentlyContinue
    }
}

if ($mutex) { $mutex.ReleaseMutex() }
if ($overall -eq 'passed') { exit 0 } else { exit 1 }
