# UI regression capture for atw.
# Launches the app in an isolated data root, walks all 12 pages by keyboard shortcuts,
# captures each window off-screen with PrintWindow, and runs scripts/ui_audit.py to build
# a contact sheet + layout metrics report.
param(
    [string]$Exe = "",
    [string]$AtwHome = "",
    [string]$OutDir = "",
    [int]$StartupWaitMs = 11000,
    [int]$PageWaitMs = 1800,
    [switch]$LeaveOpen,
    [switch]$NoPython
)

$ErrorActionPreference = "Stop"
if (-not $Exe) {
    $candidates = @(
        (Join-Path $PSScriptRoot "..\target\release\atw.exe"),
        (Join-Path $PSScriptRoot "..\..\release\atw\atw.exe")
    )
    $Exe = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $Exe) { $Exe = $candidates[1] }
}
$Exe = [System.IO.Path]::GetFullPath($Exe)
if (-not (Test-Path $Exe)) { throw "atw.exe not found: $Exe" }
if (-not $AtwHome) { $AtwHome = Join-Path (Split-Path $Exe) "data" }
$AtwHome = [System.IO.Path]::GetFullPath($AtwHome)
if (-not $OutDir) { $OutDir = Join-Path $env:TEMP "atw-ui-audit" }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
Get-ChildItem $OutDir -Filter "*.png" -ErrorAction SilentlyContinue | Remove-Item -Force

Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class AtwAuditWin {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
}
"@
[AtwAuditWin]::SetProcessDPIAware() | Out-Null

Get-Process atw -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep -Milliseconds 600

$psi = New-Object System.Diagnostics.ProcessStartInfo
$psi.FileName = $Exe
$psi.WorkingDirectory = Split-Path $Exe
$psi.UseShellExecute = $false
$psi.EnvironmentVariables["ATW_HOME"] = $AtwHome
$proc = [System.Diagnostics.Process]::Start($psi)

$hwnd = [IntPtr]::Zero
$deadline = (Get-Date).AddMilliseconds($StartupWaitMs + 12000)
while ((Get-Date) -lt $deadline) {
    Start-Sleep -Milliseconds 400
    $p = Get-Process -Id $proc.Id -ErrorAction SilentlyContinue
    if (-not $p) { throw "atw exited during startup" }
    if ($p.MainWindowHandle -ne [IntPtr]::Zero) { $hwnd = $p.MainWindowHandle; break }
}
if ($hwnd -eq [IntPtr]::Zero) {
    Get-Process atw -ErrorAction SilentlyContinue | Stop-Process -Force
    throw "atw main window did not appear"
}
Start-Sleep -Milliseconds $StartupWaitMs

function Save-WindowShot([string]$Name) {
    if ([AtwAuditWin]::IsIconic($hwnd)) { [AtwAuditWin]::ShowWindow($hwnd, 9) | Out-Null }
    [AtwAuditWin]::SetForegroundWindow($hwnd) | Out-Null
    Start-Sleep -Milliseconds 180
    $r = New-Object AtwAuditWin+RECT
    [AtwAuditWin]::GetWindowRect($hwnd, [ref]$r) | Out-Null
    $w = [Math]::Max(1, $r.R - $r.L)
    $h = [Math]::Max(1, $r.B - $r.T)
    $bmp = New-Object System.Drawing.Bitmap $w, $h
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $hdc = $g.GetHdc()
    [AtwAuditWin]::PrintWindow($hwnd, $hdc, 2) | Out-Null
    $g.ReleaseHdc($hdc)
    $g.Dispose()
    $path = Join-Path $OutDir ("$Name.png")
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    Write-Output ("captured {0} {1}x{2}" -f $Name, $w, $h)
}

# (name, key, extra settle time in ms) — pages that auto-load real data get longer.
$pages = @(
    @("01-dashboard", "1", 500),
    @("02-stock", "2", 600),
    @("03-news", "3", 600),
    @("04-screener", "4", 5200),
    @("05-ai", "5", 600),
    @("06-agents", "6", 600),
    @("07-research", "7", 600),
    @("08-quant", "8", 6500),
    @("09-review", "9", 600),
    @("10-signal", "0", 2600),
    @("11-portfolio", "-", 600),
    @("12-settings", "=", 600)
)

foreach ($item in $pages) {
    $name = $item[0]
    $key = $item[1]
    $extra = $item[2]
    [AtwAuditWin]::SetForegroundWindow($hwnd) | Out-Null
    Start-Sleep -Milliseconds 120
    [System.Windows.Forms.SendKeys]::SendWait($key)
    Start-Sleep -Milliseconds $PageWaitMs
    if ($extra -gt 0) { Start-Sleep -Milliseconds $extra }
    Save-WindowShot $name
}

if (-not $LeaveOpen) {
    Get-Process atw -ErrorAction SilentlyContinue | Stop-Process -Force
}

if (-not $NoPython) {
    $py = Get-Command python -ErrorAction SilentlyContinue
    if ($py) {
        & python (Join-Path $PSScriptRoot "ui_audit.py") $OutDir
    } else {
        Write-Warning "python not found; skipped ui_audit.py"
    }
}
