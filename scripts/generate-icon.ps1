# Generates rustypad's application icon files from assets/icon.svg.
# Requires Windows PowerShell 5.1+ with System.Drawing (built into Windows) and
# Inkscape 1.2+ (a custom path can be set with the INKSCAPE_EXE environment
# variable). Set INKSCAPE_EXE to the Inkscape console or GUI executable.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\generate-icon.ps1

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$assets = Join-Path $root 'assets'
$windowsAssets = Join-Path $assets 'windows'
$svgPath = Join-Path $assets 'icon.svg'
if (-not (Test-Path -LiteralPath $svgPath -PathType Leaf)) {
    throw "Missing icon source: $svgPath"
}

$inkscape = $env:INKSCAPE_EXE
if (-not $inkscape) {
    $candidates = @(
        'C:\Program Files\Inkscape\bin\inkscape.com',
        'C:\Program Files\Inkscape\bin\inkscape.exe',
        'C:\Program Files (x86)\Inkscape\bin\inkscape.com',
        'C:\Program Files (x86)\Inkscape\bin\inkscape.exe'
    )
    foreach ($candidate in $candidates) {
        if (Test-Path -LiteralPath $candidate -PathType Leaf) {
            $inkscape = $candidate
            break
        }
    }
}
if (-not $inkscape) {
    $command = Get-Command inkscape.com, inkscape -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($command) { $inkscape = $command.Source }
}
if (-not $inkscape -or -not (Test-Path -LiteralPath $inkscape -PathType Leaf)) {
    throw 'Inkscape is required to render assets/icon.svg. Install Inkscape or set INKSCAPE_EXE.'
}

New-Item -ItemType Directory -Force -Path $assets, $windowsAssets | Out-Null

$temp = Join-Path ([System.IO.Path]::GetTempPath()) ('rustypad-icon-' + [System.Guid]::NewGuid().ToString('N'))
[System.IO.Directory]::CreateDirectory($temp) | Out-Null

function Get-PngBytes {
    param([string]$Path)
    return [System.IO.File]::ReadAllBytes($Path)
}

try {
    $pngSizes = 16, 24, 32, 48, 64, 128, 256
    $frames = @()
    foreach ($size in $pngSizes) {
        $out = Join-Path $temp ("icon-$size.png")
        & $inkscape $svgPath --export-type=png --export-filename=$out --export-width=$size --export-height=$size --export-area-page | Out-Null
        if ($LASTEXITCODE -ne 0 -or -not (Test-Path -LiteralPath $out -PathType Leaf)) {
            throw "Inkscape failed to render ${size}x${size} icon (exit $LASTEXITCODE)."
        }
        $png = Get-PngBytes $out
        $frames += ,@($size, $png)
        if ($size -in 64, 128, 256) {
            [System.IO.File]::WriteAllBytes((Join-Path $assets "icon-$size.png"), $png)
        }
    }

    # Write a PNG-compressed multi-resolution ICO (supported since Windows Vista).
    $icoPath = Join-Path $assets 'rustypad.ico'
    $fs = [System.IO.File]::Create($icoPath)
    $bw = New-Object System.IO.BinaryWriter($fs)
    $bw.Write([UInt16]0)            # reserved
    $bw.Write([UInt16]1)            # icon resource
    $bw.Write([UInt16]$frames.Count)
    $offset = 6 + (16 * $frames.Count)
    foreach ($frame in $frames) {
        $size = [int]$frame[0]
        $data = [byte[]]$frame[1]
        $dim = if ($size -ge 256) { 0 } else { $size }
        $bw.Write([byte]$dim)
        $bw.Write([byte]$dim)
        $bw.Write([byte]0)          # palette
        $bw.Write([byte]0)          # reserved
        $bw.Write([UInt16]1)        # colour planes
        $bw.Write([UInt16]32)       # bits per pixel
        $bw.Write([UInt32]$data.Length)
        $bw.Write([UInt32]$offset)
        $offset += $data.Length
    }
    foreach ($frame in $frames) {
        $bw.Write([byte[]]$frame[1])
    }
    $bw.Dispose()
    $fs.Dispose()

    Copy-Item -Force $icoPath (Join-Path $windowsAssets 'rustypad.ico')
    Write-Host "Generated icon assets from $svgPath into $assets"
} finally {
    if (Test-Path -LiteralPath $temp) {
        [System.IO.Directory]::Delete($temp, $true)
    }
}
