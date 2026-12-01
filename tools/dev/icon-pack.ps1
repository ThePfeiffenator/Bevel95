# icon-pack.ps1: brings the icon pack into Bevel95 (bevel_core::icon_pack).
#
# Reads every delivered folder private\probes\icon-pack\*\manifest.json (a list of entries: id,
# name, exe [program file names], store_name, sure) with its icons\<id>\16.png and 32.png, checks
# each entry strictly (both pictures there, exactly 16x16 and 32x32, alpha only 0 or 255; the id
# lower-case letters, digits and hyphens; each program file a lower-case name ending .exe) and
# refuses a bad one with a plain message (the others are still brought in). Writes the pictures
# as raw RGBA into art\assets\icon-pack, their entries art\src\icon_pack.rs and the table
# core\src\icon_pack_table.rs (the work is done by core\tests\icon_pack.rs, write_icon_pack).
# Another folder of deliveries: set BEVEL95_ICON_PACK to it first.
#
# Run from the repository folder:
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\dev\icon-pack.ps1
# then build and install as usual (tools\install.ps1). Nothing here runs the delivered folders'
# own scripts.
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location -LiteralPath $repo
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
# cargo writes its progress to the error stream: not an error here.
$ErrorActionPreference = 'Continue'
$out = & cargo test -p bevel-core --test icon_pack -- --ignored --exact write_icon_pack --nocapture 2>&1
$ErrorActionPreference = 'Stop'
$lines = $out | ForEach-Object { "$_" } | Where-Object { $_ -match '^(REFUSED|packed|store name|\d+ entries)' }
$lines
if ($LASTEXITCODE -ne 0) { $out | Select-Object -Last 20; throw 'the icon pack could not be written' }
if ($lines | Where-Object { $_ -like 'REFUSED*' }) { Write-Warning 'Some entries were refused (above); the rest were brought in.' }
