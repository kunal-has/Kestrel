# Run this from an Administrator PowerShell while Kestrel is running.
# It restores Kestrel's window, captures all 6 tabs cleanly into
# website\public\screenshots\, and returns Kestrel to Overview.

Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class WinCap {
  public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
  [DllImport("user32.dll", CharSet = CharSet.Auto)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder lpString, int nMaxCount);
  [DllImport("user32.dll", CharSet = CharSet.Auto)] public static extern int GetClassName(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
  [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr hWnd);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
  [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hWnd);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int X, int Y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint dwFlags, uint dx, uint dy, uint dwData, IntPtr dwExtraInfo);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr hwnd, int dwAttribute, out RECT pvAttribute, int cbAttribute);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();

  public static IntPtr FindKestrelMainWindow(uint targetPid) {
    IntPtr found = IntPtr.Zero;
    EnumWindows((hWnd, lParam) => {
      uint pid;
      GetWindowThreadProcessId(hWnd, out pid);
      if (pid == targetPid) {
        var title = new StringBuilder(128);
        GetWindowText(hWnd, title, title.Capacity);
        var cls = new StringBuilder(128);
        GetClassName(hWnd, cls, cls.Capacity);
        if (title.ToString() == "Kestrel" && cls.ToString() == "Window Class") {
          found = hWnd;
          return false;
        }
      }
      return true;
    }, IntPtr.Zero);
    return found;
  }
}
"@
[WinCap]::SetProcessDPIAware() | Out-Null

$p = Get-Process -Name 'Kestrel' -ErrorAction Stop | Select-Object -First 1
$h = [WinCap]::FindKestrelMainWindow([uint32]$p.Id)
if ($h -eq [IntPtr]::Zero) { throw "Kestrel main window not found. Make sure Kestrel is running." }

$dpi = [WinCap]::GetDpiForWindow($h)
if ($dpi -eq 0) { $dpi = 96 }
$scale = $dpi / 96.0
$targetW = [int](1260 * $scale)
$targetH = [int](788 * $scale)

[WinCap]::ShowWindow($h, 9) | Out-Null
Start-Sleep -Milliseconds 300
[WinCap]::SetWindowPos($h, [IntPtr](-1), 80, 50, $targetW, $targetH, 0x0040) | Out-Null
[WinCap]::BringWindowToTop($h) | Out-Null
[WinCap]::SetForegroundWindow($h) | Out-Null
Start-Sleep -Milliseconds 900

$r = New-Object WinCap+RECT
$hr = [WinCap]::DwmGetWindowAttribute($h, 9, [ref]$r, [Runtime.InteropServices.Marshal]::SizeOf([type][WinCap+RECT]))
if ($hr -ne 0) { [WinCap]::GetWindowRect($h, [ref]$r) | Out-Null }
$w = $r.Right - $r.Left
$ht = $r.Bottom - $r.Top
if ($w -lt 900 -or $ht -lt 500) { throw "Run this script from an Administrator PowerShell (window stayed ${w}x${ht})." }

$outDir = Join-Path $PSScriptRoot '..\public\screenshots'
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$tabs = @('overview', 'thermal', 'lighting', 'power', 'hardware', 'diagnostics')
for ($i = 0; $i -lt $tabs.Count; $i++) {
  $cx = [int]($r.Left + (37.0 * $scale))
  $cy = [int]($r.Top + ((108.0 + ($i * 44.0)) * $scale))
  [WinCap]::SetCursorPos($cx, $cy) | Out-Null
  Start-Sleep -Milliseconds 80
  [WinCap]::mouse_event(0x0002, 0, 0, 0, [IntPtr]::Zero)
  Start-Sleep -Milliseconds 40
  [WinCap]::mouse_event(0x0004, 0, 0, 0, [IntPtr]::Zero)
  [WinCap]::SetCursorPos([int]($r.Left + ($w * 0.5)), [int]($r.Top + ($ht - 8))) | Out-Null
  Start-Sleep -Milliseconds 750

  $bmp = New-Object System.Drawing.Bitmap($w, $ht)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($r.Left, $r.Top, 0, 0, (New-Object System.Drawing.Size($w, $ht)))
  $g.Dispose()
  $path = Join-Path $outDir ($tabs[$i] + '.png')
  $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
  $bmp.Dispose()
  Write-Output ("Saved {0} ({1} KB)" -f $tabs[$i], [math]::Round((Get-Item $path).Length / 1KB, 1))
}

[WinCap]::SetCursorPos([int]($r.Left + (37.0 * $scale)), [int]($r.Top + (108.0 * $scale))) | Out-Null
Start-Sleep -Milliseconds 60
[WinCap]::mouse_event(0x0002, 0, 0, 0, [IntPtr]::Zero)
Start-Sleep -Milliseconds 30
[WinCap]::mouse_event(0x0004, 0, 0, 0, [IntPtr]::Zero)
[WinCap]::SetWindowPos($h, [IntPtr](-2), 0, 0, 0, 0, 0x0001 -bor 0x0002) | Out-Null
Write-Output 'Done! All 6 screenshots saved to website\public\screenshots\'
