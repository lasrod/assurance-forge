# Who holds the installed application's file, for the Windows package tests
# (#1230); dot-sourced by association-cycle.ps1 and windows-package-check.ps1.
#
# Tauri's installer and uninstaller (CheckIfAppIsRunning, in its NSIS
# template's utils.nsh) ask Windows' Restart Manager which processes hold the
# application's file before they change anything. In a silent run they close
# those they may and exit with 2 when one is left: the application started by
# another user, or a process of the system that read the file for a moment.
# These functions ask the same, so a test can tell the two apart.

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
    // The processes that hold the file, and why they may not be closed
    // (1, RmRebootReasonPermissionDenied, when that is not allowed); null,
    // with the error, when Restart Manager cannot say.
    public static Info[] Of(string file, out uint reasons, out string error) {
        reasons = 0;
        error = null;
        uint session;
        int code = RmStartSession(out session, 0, new System.Text.StringBuilder(33));
        if (code != 0) { error = "Restart Manager did not start: " + code; return null; }
        try {
            code = RmRegisterResources(session, 1, new[] { file }, 0, IntPtr.Zero, 0, null);
            if (code != 0) { error = "Restart Manager did not take the file: " + code; return null; }
            uint needed, count = 32;
            var list = new Info[count];
            code = RmGetList(session, out needed, ref count, list, ref reasons);
            if (code != 0) { error = "Restart Manager gave no list: " + code; return null; }
            Array.Resize(ref list, (int)count);
            return list;
        } finally { RmEndSession(session); }
    }
}
'@

# One line for each process that holds $file: its id, name, kind and path,
# with the reasons it may not be closed; none when nothing holds it.
function Get-Holders([string] $file) {
    $reasons = [uint32] 0
    $error_ = $null
    $list = [AfHolders]::Of($file, [ref] $reasons, [ref] $error_)
    if ($null -eq $list) { return @($error_) }
    foreach ($holder in $list) {
        $path = (Get-Process -Id $holder.Id -ErrorAction SilentlyContinue).Path
        "process $($holder.Id), $($holder.App) $($holder.Service), kind $($holder.Kind), reason $reasons, $(if ($path) { $path } else { 'path not readable' })"
    }
}

# Waits, before the installer or the uninstaller runs over an installed copy,
# until no process holds the application's $file, and nothing has for
# $QuietMs (#1230). Every holder seen is printed, so one that keeps coming
# back is in the log. A process run from $folder is the application itself
# (or af-mcp beside it), which nothing in these tests starts: that fails at
# once, as does a holder still there after $Seconds. The uninstaller's own
# check is not changed or skipped: it runs as a user's would, after the
# system has let go of a file it has just been given.
function Wait-Released([string] $file, [string] $folder, [int] $Seconds = 30, [int] $QuietMs = 2000) {
    if (-not (Test-Path $file)) { return }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $quietSince = 0
    $seen = @{}
    while ($true) {
        $own = @(Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith("$folder\", [StringComparison]::OrdinalIgnoreCase) })
        if ($own) {
            $own | ForEach-Object { Write-Host "-- running from the install folder: process $($_.Id) $($_.Path)" }
            throw "the application or a program beside it runs from $folder"
        }
        $holders = @(Get-Holders $file)
        $now = $clock.ElapsedMilliseconds
        if ($holders) {
            foreach ($holder in $holders) {
                if (-not $seen.ContainsKey($holder)) {
                    $seen[$holder] = $true
                    Write-Host "-- after $now ms, $(Split-Path -Leaf $file) is held by: $holder"
                }
            }
            $quietSince = $now
        } elseif ($now - $quietSince -ge $QuietMs) {
            if ($seen.Count) { Write-Host "-- released after $quietSince ms" }
            return
        }
        if ($now -ge $Seconds * 1000) {
            throw "$file was not left alone for $QuietMs ms within $Seconds s; held by: $($seen.Keys -join '; ')"
        }
        Start-Sleep -Milliseconds 20
    }
}
