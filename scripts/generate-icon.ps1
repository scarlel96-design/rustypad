# Generates rustypad's original application icon (PNG + multi-size ICO).
# Requires Windows PowerShell 5.1+ with System.Drawing (built into Windows).
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\generate-icon.ps1

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$assets = Join-Path $root 'assets'
$windowsAssets = Join-Path $assets 'windows'
New-Item -ItemType Directory -Force -Path $assets, $windowsAssets | Out-Null

function New-RoundedRectPath {
    param([single]$X, [single]$Y, [single]$W, [single]$H, [single]$R)
    $path = New-Object System.Drawing.Drawing2D.GraphicsPath
    $d = $R * 2
    $path.AddArc($X, $Y, $d, $d, 180, 90)
    $path.AddArc($X + $W - $d, $Y, $d, $d, 270, 90)
    $path.AddArc($X + $W - $d, $Y + $H - $d, $d, $d, 0, 90)
    $path.AddArc($X, $Y + $H - $d, $d, $d, 90, 90)
    $path.CloseFigure()
    return $path
}

function New-rustypadBitmap {
    param([int]$Size)
    $bmp = New-Object System.Drawing.Bitmap($Size, $Size, [System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.CompositingQuality = [System.Drawing.Drawing2D.CompositingQuality]::HighQuality
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.Clear([System.Drawing.Color]::Transparent)
    $scale = $Size / 256.0
    $g.ScaleTransform($scale, $scale)

    # Warm charcoal tile (solid colour: no decorative gradients).
    $tile = New-RoundedRectPath 8 8 240 240 56
    $tileBrush = New-Object System.Drawing.SolidBrush([System.Drawing.ColorTranslator]::FromHtml('#2A211E'))
    $g.FillPath($tileBrush, $tile)

    # Soft inner edge for a crisp silhouette on light and dark backgrounds.
    $edgePen = New-Object System.Drawing.Pen([System.Drawing.ColorTranslator]::FromHtml('#4A3932'), 4)
    $g.DrawPath($edgePen, $tile)

    # Paper sheet.
    $page = New-RoundedRectPath 70 46 116 164 20
    $pageBrush = New-Object System.Drawing.SolidBrush([System.Drawing.ColorTranslator]::FromHtml('#FFF4E8'))
    $g.FillPath($pageBrush, $page)

    # Folded corner (top-right), drawn over the page.
    $foldBrush = New-Object System.Drawing.SolidBrush([System.Drawing.ColorTranslator]::FromHtml('#EBD6C4'))
    $fold = New-Object System.Drawing.Drawing2D.GraphicsPath
    $fold.AddPolygon(@(
        (New-Object System.Drawing.PointF(146, 46)),
        (New-Object System.Drawing.PointF(186, 86)),
        (New-Object System.Drawing.PointF(146, 86))
    ))
    $g.FillPath($foldBrush, $fold)

    # Rust-orange text caret and baseline: a page ready for typing.
    $rust = New-Object System.Drawing.SolidBrush([System.Drawing.ColorTranslator]::FromHtml('#DE6426'))
    $caret = New-RoundedRectPath 110 82 20 66 10
    $g.FillPath($rust, $caret)
    $baseline = New-RoundedRectPath 92 162 48 14 7
    $g.FillPath($rust, $baseline)

    # Two quiet text lines beside the caret for larger sizes.
    if ($Size -ge 32) {
        $ink = New-Object System.Drawing.SolidBrush([System.Drawing.ColorTranslator]::FromHtml('#D9C5B4'))
        $line1 = New-RoundedRectPath 92 104 8 10 4
        $g.FillPath($ink, $line1)
        $line2 = New-RoundedRectPath 92 128 8 10 4
        $g.FillPath($ink, $line2)
        $ink.Dispose()
    }

    $rust.Dispose(); $foldBrush.Dispose(); $fold.Dispose(); $pageBrush.Dispose(); $page.Dispose()
    $edgePen.Dispose(); $tileBrush.Dispose(); $tile.Dispose(); $g.Dispose()
    return $bmp
}

function Get-PngBytes {
    param([System.Drawing.Bitmap]$Bitmap)
    $ms = New-Object System.IO.MemoryStream
    $Bitmap.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $bytes = $ms.ToArray()
    $ms.Dispose()
    return $bytes
}

$pngSizes = 16, 24, 32, 48, 64, 128, 256
$frames = @()
foreach ($size in $pngSizes) {
    $bmp = New-rustypadBitmap $size
    $png = Get-PngBytes $bmp
    $frames += ,@($size, $png)
    if ($size -in 64, 128, 256) {
        [System.IO.File]::WriteAllBytes((Join-Path $assets "icon-$size.png"), $png)
    }
    $bmp.Dispose()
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
$bw.Dispose(); $fs.Dispose()

Copy-Item -Force $icoPath (Join-Path $windowsAssets 'rustypad.ico')
Write-Host "Generated icon assets: $icoPath"
