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
# (e) no key; install; another program takes `.sacm`; uninstall: its
#     default is left.
# (f) a key with `Content Type` and no default: install, uninstall; only
#     `Content Type` is left.
# (g) what installing twice without the hooks leaves (our class as the
#     default and as the backup): install, uninstall; no key is left.
# (h) no key; install; the default alone is deleted; uninstall: no key.
# (i) no key; install; the whole key is deleted; uninstall: no key.

param([Parameter(Mandatory)] [string] $Installer)

$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'this runs on a CI runner only: it installs the application and writes to HKCU' }
$key = 'HKCU:\Software\Classes\.sacm'
$class = 'SACM assurance case'
$backup = "${class}_backup"
$classKey = "HKCU:\Software\Classes\$class"
$dir = Join-Path $env:RUNNER_TEMP 'af-association-cycle'
$dummy = 'af.ci.dummy'

function Show-Key([string] $when) {
    Write-Host "-- $when"
    if (Test-Path $key) {
        & reg.exe query 'HKCU\Software\Classes\.sacm' /s | Write-Host
    } else {
        Write-Host '(no .sacm key)'
    }
}

# Who holds a file, as Tauri's installer and uninstaller ask it (Restart
# Manager): each process by id, name and kind, with the reasons it may not be
# closed, 1 among them when that is not allowed (RmRebootReasonPermissionDenied).
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class AfHolders {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    public struct Info {
        public int Id; public uint StartLow; public uint StartHigh;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 256)] public string App;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 64)] public string Service;
        public int Kind; public uint Status; public uint Session; public int Restartable;
    }
    [DllImport("rstrtmgr.dll", CharSet = CharSet.Unicode)]
    static extern int RmStartSession(out uint session, int flags, System.Text.StringBuilder key);
    [DllImport("rstrtmgr.dll", CharSet = CharSet.Unicode)]
    static extern int RmRegisterResources(uint session, uint files, string[] names, uint apps, IntPtr a, uint services, string[] s);
    [DllImport("rstrtmgr.dll")]
    static extern int RmGetList(uint session, out uint needed, ref uint count, [In, Out] Info[] list, ref uint reasons);
    [DllImport("rstrtmgr.dll")]
    static extern int RmEndSession(uint session);
    public static string[] Of(string file) {
        uint session;
        int code = RmStartSession(out session, 0, new System.Text.StringBuilder(33));
        if (code != 0) return new[] { "Restart Manager did not start: " + code };
        try {
            code = RmRegisterResources(session, 1, new[] { file }, 0, IntPtr.Zero, 0, null);
            if (code != 0) return new[] { "Restart Manager did not take the file: " + code };
            uint needed, count = 32, reasons = 0;
            var list = new Info[count];
            code = RmGetList(session, out needed, ref count, list, ref reasons);
            if (code != 0) return new[] { "Restart Manager gave no list: " + code };
            var said = new string[count];
            for (int i = 0; i < count; i++)
                said[i] = "process " + list[i].Id + ", " + list[i].App + " " + list[i].Service + ", kind " + list[i].Kind + ", reason " + reasons;
            return said;
        } finally { RmEndSession(session); }
    }
}
'@

# Why an install or an uninstall may have failed (#1230). Tauri's template
# exits with 2 where it aborts: in a silent run, when a process holds the
# application's file and it cannot close it, before it changes anything. The
# holder may be gone by now, so it is asked at once.
function Show-Holders {
    if (-not (Test-Path $dir)) { Write-Host '(no install folder)'; return }
    $files = @(Get-ChildItem -Recurse -File $dir)
    foreach ($file in $files | Where-Object Extension -eq '.exe') {
        $holders = @([AfHolders]::Of($file.FullName))
        Write-Host "-- $($file.Name) is held by: $(if ($holders) { $holders -join '; ' } else { 'nothing now' })"
    }
    Write-Host '-- left in the install folder:'
    $files | ForEach-Object { Write-Host "$($_.Length) $($_.FullName)" }
    Write-Host '-- processes that run from it:'
    Get-Process | Where-Object { $_.Path -like "$dir\*" } | ForEach-Object { Write-Host "$($_.Id) $($_.Path)" }
}

function Invoke-Checked([string] $file, [string[]] $arguments) {
    $p = Start-Process -FilePath $file -ArgumentList $arguments -Wait -PassThru
    if ($p.ExitCode -ne 0) {
        Show-Holders
        throw "$file exited with $($p.ExitCode)"
    }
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

# Sets `.sacm` to exactly these values ('' is the default).
function Set-Key([hashtable] $values) {
    New-Item -Path $key -Force | Out-Null
    foreach ($name in $values.Keys) {
        $property = if ($name -eq '') { '(default)' } else { $name }
        Set-ItemProperty -Path $key -Name $property -Value $values[$name]
    }
}

function Remove-Key {
    if (Test-Path $key) { Remove-Item -Path $key -Recurse -Force }
}

# Installed: `.sacm` points at our class, registered, and the backup is
# $expectedBackup.
function Assert-Installed([string] $case, [string] $expectedBackup) {
    Show-Key "$case, installed"
    $k = Get-Item $key
    $default = $k.GetValue('')
    if ($default -ne $class) { throw "${case}: .sacm points at '$default', not '$class'" }
    if (-not (Test-Path $classKey)) { throw "${case}: the class '$class' is not registered" }
    $saved = $k.GetValue($backup)
    if ($null -eq $saved -or $saved -ne $expectedBackup) {
        throw "${case}: the backup is '$saved', not '$expectedBackup'"
    }
}

# Uninstalled: `.sacm` holds exactly $values ('' is the default) and no
# subkey, or is gone when $values is empty; our class is gone.
function Assert-Left([string] $case, [hashtable] $values) {
    Show-Key "$case, uninstalled"
    if (Test-Path $classKey) { throw "${case}: the class '$class' is left behind" }
    if ($values.Count -eq 0) {
        if (Test-Path $key) { throw "${case}: the .sacm key is left behind" }
        return
    }
    if (-not (Test-Path $key)) { throw "${case}: the .sacm key is gone" }
    $k = Get-Item $key
    $names = @($k.GetValueNames() | Sort-Object)
    $expected = @($values.Keys | Sort-Object)
    if (($names -join '|') -ne ($expected -join '|')) {
        throw "${case}: values are [$($names -join ', ')], not [$($expected -join ', ')]"
    }
    foreach ($name in $values.Keys) {
        if ($k.GetValue($name) -ne $values[$name]) {
            throw "${case}: '$name' is '$($k.GetValue($name))', not '$($values[$name])'"
        }
    }
    if ($k.SubKeyCount -ne 0) { throw "${case}: subkeys left behind" }
}

if (Test-Path $key) { Show-Key 'before'; throw 'this machine already has a .sacm key' }
if (Test-Path $classKey) { throw "this machine already has the class '$class'" }

Write-Host '(a) no .sacm key'
Install-Package
Assert-Installed '(a)' ''
Uninstall-Package
Assert-Left '(a)' @{}

Write-Host '(b) a default set first'
Set-Key @{ '' = $dummy }
Show-Key '(b), before'
Install-Package
Assert-Installed '(b)' $dummy
Uninstall-Package
Assert-Left '(b)' @{ '' = $dummy }
Remove-Key

Write-Host '(c) installed twice'
Install-Package
Install-Package
Assert-Installed '(c)' ''
Uninstall-Package
Assert-Left '(c)' @{}

Write-Host '(d) a default set first, installed twice'
Set-Key @{ '' = $dummy }
Install-Package
Install-Package
Assert-Installed '(d)' $dummy
Uninstall-Package
Assert-Left '(d)' @{ '' = $dummy }
Remove-Key

Write-Host '(e) another program takes .sacm after the install'
Install-Package
Assert-Installed '(e)' ''
Set-ItemProperty -Path $key -Name '(default)' -Value 'af.ci.other'
Show-Key '(e), taken by another program'
Uninstall-Package
Assert-Left '(e)' @{ '' = 'af.ci.other' }
Remove-Key

Write-Host '(f) a key with Content Type and no default'
Set-Key @{ 'Content Type' = 'application/x-af-ci' }
Show-Key '(f), before'
Install-Package
Assert-Installed '(f)' ''
Uninstall-Package
Assert-Left '(f)' @{ 'Content Type' = 'application/x-af-ci' }
Remove-Key

Write-Host '(g) our class as the default and as the backup'
Set-Key @{ '' = $class; $backup = $class }
Show-Key '(g), before'
Install-Package
Assert-Installed '(g)' ''
Uninstall-Package
Assert-Left '(g)' @{}

Write-Host '(h) the default deleted after the install'
Install-Package
Assert-Installed '(h)' ''
$k = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Software\Classes\.sacm', $true)
$k.DeleteValue('')
$k.Close()
Show-Key '(h), default deleted'
if ((Get-Item $key).GetValueNames() -contains '') { throw '(h): the default is still there' }
Uninstall-Package
Assert-Left '(h)' @{}

Write-Host '(i) the key deleted after the install'
Install-Package
Assert-Installed '(i)' ''
Remove-Key
Show-Key '(i), key deleted'
Uninstall-Package
Assert-Left '(i)' @{}

Write-Host 'the .sacm association cycles leave the registry as they found it'
