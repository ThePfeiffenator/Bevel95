# mail.ps1: drives Outlook Express (mail.exe) for live tests, without touching the owner's settings or files
# (made from paint.ps1). Never touches the clipboard: no Ctrl+C, X or V is sent by a live try
# unless the person's clipboard was saved first.
#
#   -Start [-Era win98] [-Scale 2] [-Window "x y w h"] [-Maximized] [-Fresh] [-Release] [-File <path>]
#         starts the built Outlook Express with its data in a scratch folder (-Data, by default
#         private\scratch\mail-live: files Outlook Express saves in a live try go there too), in the look and
#         size given; -Window writes mail.txt's remembered window (its corner in screen pixels, its
#         size in 1x pixels); -Fresh forgets mail.txt first (98's first start). Waits for the window.
#   -Snap <name>   photographs each of Outlook Express's windows alone (PrintWindow: only the window's own
#                  pixels, nothing in front of or behind it) into <Out>\<name>-<kind>.png.
#   -Click "x y" or "x y; x y; ..." [-Button left|right] [-Down] [-Up]
#                  real mouse clicks at points of Outlook Express's main window, in 1x pixels of the window.
#   -Drag "x y; x y; ..."   presses the left (or -Button right) button at the first point, moves
#                  through the others one 1x pixel step at a time, lets go at the last.
#   -Hover "x y"   moves the pointer onto a point of the main window and leaves it there.
#   -MenuClick "x y"  a click in Outlook Express's open menu.
#   -Keys "ctrl+t f10 down enter"   real key presses, sent only while a window of Outlook Express is in front.
#   -Look "win98 3"  writes the scratch settings.txt and posts Bevel95's look-changed message.
#   -Stop          closes Outlook Express (a close message to its main window).
#   -QueryEnd      posts Windows' "may the session end?" message (WM_QUERYENDSESSION) to Outlook Express's main
#                  window alone, as Windows sends it at a shut-down: nothing else is asked to end.
#
# Safety: only windows of Outlook Express's own process are clicked, photographed or closed. A click is
# made only when Outlook Express's window is what lies under that point, and keys only while one of its
# windows is in front.
param(
    [switch]$Start, [string]$Era = "win98", [int]$Scale = 2, [string]$Window = "", [switch]$Maximized, [switch]$Fresh,
    [switch]$Release, [string]$File = "", [string]$Snap = "", [string]$Click = "", [string]$Drag = "", [string]$MenuClick = "", [string]$Hover = "",
    [string]$Button = "left", [switch]$Down, [switch]$Up, [string]$Keys = "", [string]$Look = "", [switch]$Stop, [switch]$QueryEnd,
    [string]$Data = (Join-Path $PSScriptRoot '..\..\private\scratch\mail-live'), [string]$Out = ""
)
Add-Type -AssemblyName System.Drawing
$Data = [IO.Path]::GetFullPath($Data)
if (-not $Out) { $Out = Join-Path $Data 'caps' }
Add-Type -Namespace Pt -Name W -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v);
[DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowExW(IntPtr p, IntPtr after, string c, string t);
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
[DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
[DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern uint RegisterWindowMessageW(string name);
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
[DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
[DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
[DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr h, System.Text.StringBuilder s, int n);
[StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
[StructLayout(LayoutKind.Sequential)] public struct POINT { public int x, y; }
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern bool GetCursorPos(out POINT p);
[DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(POINT p);
[DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr h, uint flags);
[DllImport("user32.dll")] public static extern void mouse_event(uint f, int dx, int dy, uint d, IntPtr e);
[DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, IntPtr extra);
'@
[void][Pt.W]::SetProcessDpiAwarenessContext([IntPtr](-4))

# Only a Outlook Express built in this folder: neither the installed one nor Windows' own mail.exe is ever touched.
$built = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..\target'))
$app = Get-Process mail -ErrorAction SilentlyContinue | Where-Object { $_.Path -and $_.Path.StartsWith($built, [StringComparison]::OrdinalIgnoreCase) } | Select-Object -First 1
$settingsFile = Join-Path $Data "Bevel95\settings.txt"

# Every visible window of Outlook Express's process with one of Bevel95's window classes.
function Get-MailWindows {
    $found = @()
    if (-not $app) { return $found }
    foreach ($class in 'Bevel95Window', 'Bevel95ProgramMenu') {
        $h = [IntPtr]::Zero
        while ($true) {
            $h = [Pt.W]::FindWindowExW([IntPtr]::Zero, $h, $class, [NullString]::Value)
            if ($h -eq [IntPtr]::Zero) { break }
            $owner = 0; [void][Pt.W]::GetWindowThreadProcessId($h, [ref]$owner)
            if ($owner -eq $app.Id -and [Pt.W]::IsWindowVisible($h) -and -not [Pt.W]::IsIconic($h)) {
                $title = New-Object Text.StringBuilder 300; [void][Pt.W]::GetWindowTextW($h, $title, 300)
                $kind = if ($class -eq 'Bevel95ProgramMenu') { 'menu' } elseif ($title.ToString().EndsWith('Outlook Express')) { 'main' } else { 'box' }
                $found += [pscustomobject]@{ Handle = $h; Kind = $kind; Title = $title.ToString() }
            }
        }
    }
    return $found
}
function Get-Window([string]$kind) { Get-MailWindows | Where-Object Kind -eq $kind | Select-Object -First 1 }
function Get-Scale { [int]((Get-Content $settingsFile | Where-Object { $_ -match '^scale' }) -replace '\D', '') }

if ($Start) {
    if ($app) { throw "Outlook Express is already running (process $($app.Id))" }
    $folder = Join-Path $Data "Bevel95"
    New-Item -ItemType Directory -Force $folder | Out-Null
    [IO.File]::WriteAllText($settingsFile, "era = $Era`r`nscale = $Scale`r`n")
    $saved = Join-Path $folder "mail.txt"
    if ($Fresh -and (Test-Path $saved)) { Remove-Item $saved }
    if ($Window -or $Maximized) {
        $old = if (Test-Path $saved) { @(Get-Content $saved | Where-Object { $_ -notmatch '^(window|maximized)\s*=' }) } else { @() }
        $lines = @($old)
        if ($Window) { $lines += "window = $(($Window -split '[ ,]+') -join ',')" }
        $lines += "maximized = $([int][bool]$Maximized)"
        [IO.File]::WriteAllLines($saved, $lines)
    }
    $profile_ = if ($Release) { "release" } else { "debug" }
    $target = (& (Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe') metadata --format-version 1 --no-deps --manifest-path (Join-Path $PSScriptRoot '..\..\Cargo.toml') | ConvertFrom-Json).target_directory
    $exe = Join-Path $target "$profile_\mail.exe"
    $before = $env:LOCALAPPDATA
    $env:LOCALAPPDATA = $Data
    try { $app = if ($File) { Start-Process -FilePath $exe -ArgumentList ("`"" + [IO.Path]::GetFullPath($File) + "`"") -PassThru } else { Start-Process -FilePath $exe -PassThru } } finally { $env:LOCALAPPDATA = $before }
    for ($i = 0; $i -lt 50 -and -not (Get-Window 'main'); $i++) { Start-Sleep -Milliseconds 100 }
    $main = Get-Window 'main'
    if (-not $main) { throw "Outlook Express's window did not come up" }
    $r = New-Object Pt.W+RECT; [void][Pt.W]::GetWindowRect($main.Handle, [ref]$r)
    "started: process $($app.Id), window $($r.R - $r.L)x$($r.B - $r.T) at $($r.L),$($r.T), data in $folder"
}

# The screen point of a 1x point of one of Outlook Express's windows, refused unless that window is there.
function Get-Point($w, [string]$where) {
    $s = Get-Scale
    $r = New-Object Pt.W+RECT; [void][Pt.W]::GetWindowRect($w.Handle, [ref]$r)
    $xy = $where -split '[ ,]+'
    $p = New-Object Pt.W+POINT; $p.x = $r.L + [int]$xy[0] * $s + [int]($s / 2); $p.y = $r.T + [int]$xy[1] * $s + [int]($s / 2)
    if ([Pt.W]::GetAncestor([Pt.W]::WindowFromPoint($p), 2) -ne $w.Handle) { throw "another window covers Outlook Express's $($w.Kind) window at ${where}: nothing was done there" }
    return $p
}
$flags = switch ($Button) { 'right' { @(0x0008, 0x0010) } default { @(0x0002, 0x0004) } }

function Press([string]$kind, [string]$points) {
    $w = Get-Window $kind
    if (-not $w) { throw "Outlook Express has no $kind window open" }
    $old = New-Object Pt.W+POINT; [void][Pt.W]::GetCursorPos([ref]$old)
    $done = 0
    foreach ($where in ($points -split ';' | ForEach-Object { $_.Trim() } | Where-Object { $_ })) {
        $p = Get-Point $w $where
        [void][Pt.W]::SetCursorPos($p.x, $p.y); Start-Sleep -Milliseconds 60
        if (-not $Up) { [Pt.W]::mouse_event($flags[0], 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 40 }
        if (-not $Down) { [Pt.W]::mouse_event($flags[1], 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 40 }
        Start-Sleep -Milliseconds 60
        $done++
    }
    if (-not $Down) { [void][Pt.W]::SetCursorPos($old.x, $old.y) }
    "$done $Button click(s) in the $kind window"
}
if ($Hover) {
    $w = Get-Window 'main'
    if (-not $w) { throw "Outlook Express's window is not showing" }
    $p = Get-Point $w $Hover
    [void][Pt.W]::SetCursorPos($p.x - 2, $p.y); Start-Sleep -Milliseconds 60
    [void][Pt.W]::SetCursorPos($p.x, $p.y); Start-Sleep -Milliseconds 200
    "pointer at $Hover of the main window"
}
if ($Click) { Press 'main' $Click }
if ($MenuClick) { Press 'menu' $MenuClick }
if ($Drag) {
    $w = Get-Window 'main'
    if (-not $w) { throw "Outlook Express's window is not showing" }
    $pts = @($Drag -split ';' | ForEach-Object { $_.Trim() } | Where-Object { $_ } | ForEach-Object { , [int[]]($_ -split '[ ,]+') })
    foreach ($q in $pts) { [void](Get-Point $w "$($q[0]) $($q[1])") }
    $s = Get-Scale
    $r = New-Object Pt.W+RECT; [void][Pt.W]::GetWindowRect($w.Handle, [ref]$r)
    $old = New-Object Pt.W+POINT; [void][Pt.W]::GetCursorPos([ref]$old)
    $at = { param($x, $y) [void][Pt.W]::SetCursorPos($r.L + $x * $s + [int]($s / 2), $r.T + $y * $s + [int]($s / 2)) }
    & $at $pts[0][0] $pts[0][1]; Start-Sleep -Milliseconds 60
    [Pt.W]::mouse_event($flags[0], 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 40
    for ($i = 1; $i -lt $pts.Count; $i++) {
        $a = $pts[$i - 1]; $b = $pts[$i]
        $n = [Math]::Max([Math]::Abs($b[0] - $a[0]), [Math]::Abs($b[1] - $a[1]))
        for ($k = 1; $k -le $n; $k++) { & $at ($a[0] + [Math]::Round(($b[0] - $a[0]) * $k / $n)) ($a[1] + [Math]::Round(($b[1] - $a[1]) * $k / $n)); Start-Sleep -Milliseconds 8 }
    }
    [Pt.W]::mouse_event($flags[1], 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 80
    [void][Pt.W]::SetCursorPos($old.x, $old.y)
    "dragged through $($pts.Count) points"
}

if ($Keys) {
    $front = [Pt.W]::GetForegroundWindow()
    if (-not (Get-MailWindows | Where-Object { $_.Handle -eq $front })) { throw "no window of Outlook Express is in front: no key sent" }
    Start-Sleep -Milliseconds 150
    $vk = @{ tab = 0x09; space = 0x20; enter = 0x0D; esc = 0x1B; down = 0x28; up = 0x26; left = 0x25; right = 0x27; ctrl = 0x11; shift = 0x10; alt = 0x12; back = 0x08; del = 0x2E; home = 0x24; end = 0x23; pgup = 0x21; pgdn = 0x22; f4 = 0x73; f10 = 0x79 }
    foreach ($k in $Keys -split ' ') {
        $codes = @(($k -split '\+') | ForEach-Object { if ($vk.ContainsKey($_)) { $vk[$_] } else { [byte][char]$_.ToUpper() } })
        foreach ($c in $codes) { [Pt.W]::keybd_event([byte]$c, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 30 }
        [array]::Reverse($codes)
        foreach ($c in $codes) { [Pt.W]::keybd_event([byte]$c, 0, 2, [IntPtr]::Zero); Start-Sleep -Milliseconds 30 }
        Start-Sleep -Milliseconds 150
    }
    "keys sent: $Keys"
}

if ($QueryEnd) {
    $main = Get-Window 'main'
    if (-not $main) { throw "Outlook Express is not showing" }
    [void][Pt.W]::PostMessageW($main.Handle, 0x0011, [IntPtr]::Zero, [IntPtr]::Zero)
    "WM_QUERYENDSESSION posted to Outlook Express's window"
}

if ($Look) {
    $main = Get-Window 'main'
    if (-not $main) { throw "Outlook Express is not showing" }
    $parts = $Look -split '[ ,]+'
    [IO.File]::WriteAllText($settingsFile, "era = $($parts[0])`r`nscale = $($parts[1])`r`n")
    $message = [Pt.W]::RegisterWindowMessageW('Bevel95.LookChanged')
    [void][Pt.W]::PostMessageW($main.Handle, $message, [IntPtr]::Zero, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 400
    "look changed to $Look"
}

if ($Snap) {
    New-Item -ItemType Directory -Force $Out | Out-Null
    Start-Sleep -Milliseconds 300
    $n = 0
    foreach ($w in Get-MailWindows) {
        $r = New-Object Pt.W+RECT; [void][Pt.W]::GetWindowRect($w.Handle, [ref]$r)
        $bmp = New-Object Drawing.Bitmap ($r.R - $r.L), ($r.B - $r.T)
        $g = [Drawing.Graphics]::FromImage($bmp); $hdc = $g.GetHdc()
        [void][Pt.W]::PrintWindow($w.Handle, $hdc, 2)
        $g.ReleaseHdc($hdc); $g.Dispose()
        $file = Join-Path $Out "$Snap-$($w.Kind).png"
        $bmp.Save($file); $bmp.Dispose()
        "$($w.Kind): $($r.R - $r.L)x$($r.B - $r.T) at $($r.L),$($r.T) -> $file"
        $n++
    }
    if ($n -eq 0) { "no window of Outlook Express is showing" }
}

if ($Stop) {
    $main = Get-Window 'main'
    if ($main) { [void][Pt.W]::PostMessageW($main.Handle, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero) }
    elseif ($app) { "Outlook Express's window is not showing (minimized?): stopping its process"; Stop-Process -Id $app.Id }
    $alive = { $app -and (Get-Process -Id $app.Id -ErrorAction SilentlyContinue) }
    for ($i = 0; $i -lt 30 -and (& $alive); $i++) { Start-Sleep -Milliseconds 100 }
    if (& $alive) { "Outlook Express is still running" } else { "Outlook Express is closed" }
}
