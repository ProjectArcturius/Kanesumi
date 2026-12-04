param([string]$out, [switch]$launch)
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public class W { [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
[DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
[DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h,int x,int y,int w,int hh,bool r);
[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
public struct RECT { public int L,T,R,B; } }
"@
[W]::SetProcessDPIAware() | Out-Null
if ($launch) {
  $pfn = (Get-AppxPackage Microsoft.XAMLControlsGallery).PackageFamilyName
  Start-Process "shell:AppsFolder\$pfn!App"
  Start-Sleep 6
}
$p = Get-Process ApplicationFrameHost | Where-Object { $_.MainWindowTitle -like '*Gallery*' } | Select-Object -First 1
if (-not $p) { Get-Process | Where-Object { $_.MainWindowTitle } | Select ProcessName,MainWindowTitle | Format-Table; exit 1 }
$h = $p.MainWindowHandle
if ($launch) { [W]::MoveWindow($h, 40, 40, 1440, 945, $true) | Out-Null; Start-Sleep 2 }
[W]::SetForegroundWindow($h) | Out-Null; Start-Sleep -Milliseconds 800
$r = New-Object W+RECT; [W]::GetWindowRect($h, [ref]$r) | Out-Null
$w = $r.R - $r.L; $hh = $r.B - $r.T
$bmp = New-Object System.Drawing.Bitmap $w, $hh
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($r.L, $r.T, 0, 0, $bmp.Size)
$bmp.Save($out); "saved $w x $hh"
