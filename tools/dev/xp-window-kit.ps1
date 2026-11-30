# xp-window-kit.ps1: brings the XP WINDOW masters (4x PNGs with a see-through channel: the frame,
# the caption buttons and glyphs, the folder window's rebar, toolbar, address bar, scroll bars, tabs,
# Details header and task pane) into art\assets\xp4\window as the raw RGBA files the programs are
# built with, and writes art\src\xp_window.rs, the list of them (XP folder windows, second round).
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\dev\xp-window-kit.ps1 [-Kit <folder>]
#
# The kit folder defaults to $env:BEVEL95_PRIVATE\probes\xp-folders\masters-kit (or private\... in
# this checkout). To replace a master: put the new PNG in the kit under the same file name (its sides
# must stay 4 times the part's), run this script, then build and install as always. Masters that are
# the same picture pixel for pixel are stored once (several names, one file). The kit's left-out
# pictures (the folder icon, the throbber made from the 38-pixel flag) are not brought in.
param([string]$Kit = '')
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
if (-not $Kit) {
    $private = if ($env:BEVEL95_PRIVATE) { $env:BEVEL95_PRIVATE } else { Join-Path $root 'private' }
    $Kit = Join-Path $private 'probes\xp-folders\masters-kit'
}
$out = Join-Path $root 'art\assets\xp4\window'
if (Test-Path -LiteralPath $out) { Remove-Item -LiteralPath $out -Recurse -Force }
New-Item -ItemType Directory -Force $out | Out-Null
Add-Type -AssemblyName System.Drawing
$skip = @('folder-closed-128-4x.png', 'throbber-from-38-4x.png')
$files = Get-ChildItem -LiteralPath $Kit -Filter '*-4x.png' | Where-Object { $skip -notcontains $_.Name } | Sort-Object Name
$sha = [Security.Cryptography.SHA256]::Create()
$stored = @{}   # content hash -> stored file name
$entries = New-Object System.Collections.Generic.List[string]
$consts = New-Object System.Collections.Generic.List[string]
$bytesTotal = 0
foreach ($f in $files) {
    $name = $f.Name -replace '-4x\.png$', ''
    $b = [Drawing.Bitmap]::new($f.FullName)
    try {
        $w = $b.Width; $h = $b.Height
        if ($w % 4 -ne 0 -or $h % 4 -ne 0) { throw "$($f.Name) is $($w)x$($h): not 4 times a part" }
        $data = $b.LockBits([Drawing.Rectangle]::new(0, 0, $w, $h), 'ReadOnly', [Drawing.Imaging.PixelFormat]::Format32bppArgb)
        $bytes = New-Object byte[] ($w * $h * 4)
        [Runtime.InteropServices.Marshal]::Copy($data.Scan0, $bytes, 0, $bytes.Length)
        $b.UnlockBits($data)
    } finally { $b.Dispose() }
    # BGRA (straight alpha, as GDI+ reads it) to RGBA
    for ($i = 0; $i -lt $bytes.Length; $i += 4) { $t = $bytes[$i]; $bytes[$i] = $bytes[$i + 2]; $bytes[$i + 2] = $t }
    $hash = [BitConverter]::ToString($sha.ComputeHash($bytes))
    if (-not $stored.ContainsKey($hash)) {
        [IO.File]::WriteAllBytes((Join-Path $out "$name.rgba"), $bytes)
        $stored[$hash] = $name
        $bytesTotal += $bytes.Length
        $const = ($name -replace '-', '_').ToUpperInvariant()
        $consts.Add("const $($const): &[u8] = include_bytes!(`"../assets/xp4/window/$name.rgba`");")
    }
    $const = ($stored[$hash] -replace '-', '_').ToUpperInvariant()
    $entries.Add("    xp(`"xp4/window/$name`", $const), // $($w / 4)x$($h / 4) at 1x")
}
$rs = @"
//! Windows XP's window parts as 4x masters (XP folder windows, second round, step 1): stand-ins made
//! by a worker on 2026-11-30 from luna.msstyles' and shell32's 1x parts, drawn again at 4 times the
//! size (not XP's own pixels, not yet the owner's). Laid above size 1 in the "upscaled" way by
//! ``core::luna`` (``luna::master``). Written by ``tools/dev/xp-window-kit.ps1``: do not edit by hand.
//! A picture that is the same pixel for pixel under several names is stored once.

use crate::{Art, Depth, Entry, Look};

const XP: &[Look] = &[Look::WinXp];

const fn xp(what: &'static str, bytes: &'static [u8]) -> Entry {
    Entry { what, looks: XP, depth: Depth::TrueColor, art: Art::Bytes(bytes) }
}

$($consts -join "`n")

#[rustfmt::skip]
pub(crate) const ENTRIES: &[Entry] = &[
$($entries -join "`n")
];
"@
$rs = $rs -replace "``", '`'
[IO.File]::WriteAllText((Join-Path $root 'art\src\xp_window.rs'), ($rs -replace "`r`n", "`n") + "`n")
"Done: $($files.Count) masters, $($stored.Count) files ($bytesTotal bytes) in art\assets\xp4\window; art\src\xp_window.rs written."
