# Who holds the installed application's files, for the Windows package tests
# (#1230); dot-sourced by association-cycle.ps1 and windows-package-check.ps1.
#
# Tauri's installer and uninstaller (CheckIfAppIsRunning, in its NSIS
# template's utils.nsh) ask Windows' Restart Manager which processes hold
# af-desktop.exe before they change anything. In a silent run they close those
# they may and exit with 2 when one is left: the application started by
# another user, or a process of the system that reads the file for a moment
# after an install (in CI: the System process, and Explorer in another
# session, up to 0.7 s after the installer exits). These functions ask the
# same, so a test can tell the two apart.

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
    // The processes that hold any of the files, and why the list may not be
    // closed (1, RmRebootReasonPermissionDenied, when that is not allowed;
    // 2, another session; 4, a critical process). Throws when Restart
    // Manager cannot say.
    public static Info[] Of(string[] files, out uint reasons) {
        reasons = 0;
        uint session;
        int code = RmStartSession(out session, 0, new System.Text.StringBuilder(33));
        if (code != 0) throw new Exception("Restart Manager did not start: " + code);
        try {
            code = RmRegisterResources(session, (uint)files.Length, files, 0, IntPtr.Zero, 0, null);
            if (code != 0) throw new Exception("Restart Manager did not take the files: " + code);
            for (uint size = 32; ; size *= 2) {
                uint needed, count = size;
                var list = new Info[size];
                code = RmGetList(session, out needed, ref count, list, ref reasons);
                if (code == 234 && size < 4096) continue; // ERROR_MORE_DATA: more holders than room
                if (code != 0) throw new Exception("Restart Manager gave no list: " + code);
                Array.Resize(ref list, (int)count);
                return list;
            }
        } finally { RmEndSession(session); }
    }
}
'@

# The .exe files in $folder: those the installer writes over and the
# uninstaller deletes.
function Get-Programs([string] $folder) {
    @(Get-ChildItem -Recurse -File -Filter '*.exe' $folder -ErrorAction SilentlyContinue | ForEach-Object FullName)
}

# One line for each process that holds any of $files: its id, name, kind and
# path; then, when there are any, why the list may not be closed. None when
# nothing holds them.
function Get-Holders([string[]] $files) {
    if (-not $files) { return }
    $reasons = [uint32] 0
    $list = [AfHolders]::Of($files, [ref] $reasons)
    foreach ($holder in $list) {
        $path = (Get-Process -Id $holder.Id -ErrorAction SilentlyContinue).Path
        "process $($holder.Id), $($holder.App) $($holder.Service), kind $($holder.Kind), $(if ($path) { $path } else { 'path not readable' })"
    }
    if ($list.Count) { "reasons the list may not be closed: $reasons" }
}

# Why an install or an uninstall may have failed: who holds the programs in
# $folder, what is left in it, and what runs from it. The holder may be gone
# by now, so it is asked at once.
function Show-Holders([string] $folder) {
    if (-not (Test-Path $folder)) { Write-Host '(no install folder)'; return }
    foreach ($program in Get-Programs $folder) {
        $holders = try { @(Get-Holders @($program)) } catch { @("($_)") }
        Write-Host "-- $(Split-Path -Leaf $program) is held by: $(if ($holders) { $holders -join '; ' } else { 'nothing now' })"
    }
    Write-Host '-- left in the install folder:'
    Get-ChildItem -Recurse -File $folder | ForEach-Object { Write-Host "$($_.Length) $($_.FullName)" }
    Write-Host '-- processes that run from it:'
    Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith("$folder\", [StringComparison]::OrdinalIgnoreCase) } | ForEach-Object { Write-Host "$($_.Id) $($_.Path)" }
}

# Waits, before the installer or the uninstaller runs over an installed copy
# in $folder, until no process holds a program in it and none has for
# $QuietMs (#1230). Every holder seen is printed, so one that keeps coming
# back is in the log. A process run from $folder is the application itself
# (or af-mcp beside it), which nothing in these tests leaves running: that
# fails at once, as does a holder that has not let the files alone for
# $QuietMs within $Seconds, or a Restart Manager that cannot say. The
# installer's and the uninstaller's own check is not changed or skipped: it
# runs as a user's would, once the system has let go of the files it has
# just been given.
function Wait-Released([string] $folder, [int] $Seconds = 30, [int] $QuietMs = 2000) {
    if (-not (Test-Path $folder)) { return }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $quietSince = 0
    $seen = @{}
    while ($true) {
        $own = @(Get-Process | Where-Object { $_.Path -and $_.Path.StartsWith("$folder\", [StringComparison]::OrdinalIgnoreCase) })
        if ($own) {
            $own | ForEach-Object { Write-Host "-- running from the install folder: process $($_.Id) $($_.Path)" }
            throw "the application or a program beside it runs from $folder"
        }
        $holders = @(Get-Holders (Get-Programs $folder))
        $now = $clock.ElapsedMilliseconds
        if ($holders) {
            foreach ($holder in $holders) {
                if (-not $seen.ContainsKey($holder)) {
                    $seen[$holder] = $true
                    Write-Host "-- after $now ms, of the programs in ${folder}: $holder"
                }
            }
            $quietSince = $now
        } elseif ($now - $quietSince -ge $QuietMs) {
            if ($seen.Count) { Write-Host "-- released after $quietSince ms" }
            return
        }
        if ($now -ge $Seconds * 1000) {
            throw "the programs in $folder were not left alone for $QuietMs ms within $Seconds s; held by: $($seen.Keys -join '; ')"
        }
        Start-Sleep -Milliseconds 20
    }
}
