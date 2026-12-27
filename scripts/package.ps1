# Builds the release executable and creates the RustyFiles add-on package
# (rustypad-<version>-x64.zip) with SHA-256, size, icon and a local manifest.
# Never uploads or publishes anything.
# Run through package.bat (double-click) or:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\package.ps1

param(
    [switch]$SkipBuild
)

. "$PSScriptRoot\common.ps1"
Set-Location -LiteralPath $ProjectRoot

Write-Title 'rustypad: пакет для каталога RustyFiles'

$cargoToml = Get-Content -Raw -LiteralPath (Join-Path $ProjectRoot 'Cargo.toml')
if ($cargoToml -notmatch '(?m)^name\s*=\s*"rustypad"') {
    Fail 'В Cargo.toml имя пакета должно быть rustypad.'
}
if ($cargoToml -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
    Fail 'Не удалось определить версию из Cargo.toml.'
}
$version = $Matches[1]

if (-not $SkipBuild) {
    Write-Step 'Сборка release-версии (cargo build --release --locked)'
    & cargo build --release --locked
    if ($LASTEXITCODE -ne 0) {
        Fail 'Release-сборка не удалась. Посмотрите сообщения выше и повторите package.bat.'
    }
}

$exe = Join-Path $ProjectRoot 'target\release\rustypad.exe'
if (-not (Test-Path -LiteralPath $exe)) {
    Fail "Нет release-файла: $exe. Запустите package.bat без -SkipBuild."
}

$required = @('README.md', 'LICENSE', 'THIRD_PARTY_NOTICES.md')
foreach ($name in $required) {
    if (-not (Test-Path -LiteralPath (Join-Path $ProjectRoot $name))) {
        Fail "Нет обязательного файла в корне проекта: $name"
    }
}
$iconSource = Join-Path $ProjectRoot 'assets\icon-256.png'
if (-not (Test-Path -LiteralPath $iconSource)) {
    Fail 'Нет оригинальной иконки assets\icon-256.png.'
}

$dist = Join-Path $ProjectRoot 'dist'
New-Item -ItemType Directory -Path $dist -Force | Out-Null
$stage = Join-Path $dist ("_stage_" + [System.Guid]::NewGuid().ToString('N'))
$zipName = "rustypad-$version-x64.zip"
$zipPath = Join-Path $dist $zipName
$hashPath = "$zipPath.sha256"
$iconOut = Join-Path $dist 'rustypad-256.png'
$manifestPath = Join-Path $dist 'package-manifest.json'

New-Item -ItemType Directory -Path $stage -Force | Out-Null
try {
    Copy-Item -LiteralPath $exe -Destination (Join-Path $stage 'rustypad.exe')
    foreach ($name in $required) {
        Copy-Item -LiteralPath (Join-Path $ProjectRoot $name) -Destination (Join-Path $stage $name)
    }

    if (Test-Path -LiteralPath $zipPath) { Remove-Item -LiteralPath $zipPath -Force }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [System.IO.Compression.ZipFile]::CreateFromDirectory(
        $stage,
        $zipPath,
        [System.IO.Compression.CompressionLevel]::Optimal,
        $false
    )
} finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
}

Write-Step 'Проверка структуры ZIP'
$expected = @('LICENSE', 'README.md', 'THIRD_PARTY_NOTICES.md', 'rustypad.exe') | Sort-Object
$archive = [System.IO.Compression.ZipFile]::OpenRead($zipPath)
try {
    $names = @($archive.Entries | ForEach-Object { $_.FullName.Replace('\', '/') })
} finally {
    $archive.Dispose()
}
foreach ($name in $names) {
    if ($name -match '[/\\]') {
        Fail "Внутри ZIP есть вложенный путь: $name. Все файлы должны лежать в корне архива."
    }
    if ($name -match '\.(rs|pdb|toml|lock|log|tmp)$' -or $name -match '^(target|src|docs|scripts|tests|vendor)$') {
        Fail "В ZIP попал лишний файл: $name"
    }
}
if ($names -notcontains 'rustypad.exe') {
    Fail 'В корне ZIP нет rustypad.exe.'
}
$diff = Compare-Object -ReferenceObject $expected -DifferenceObject ($names | Sort-Object)
if ($diff) {
    Fail ('Состав ZIP не совпадает с ожидаемым: ' + (($diff | ForEach-Object { $_.InputObject }) -join ', '))
}
$zipCheck = [System.IO.Compression.ZipFile]::OpenRead($zipPath)
try {
    $entry = $zipCheck.Entries | Where-Object { $_.FullName.Replace('\', '/') -eq 'rustypad.exe' } | Select-Object -First 1
    $stream = $entry.Open()
    try {
        $first = New-Object byte[] 2
        [void]$stream.Read($first, 0, 2)
        if ($first[0] -ne 0x4D -or $first[1] -ne 0x5A) {
            Fail 'Файл rustypad.exe в ZIP не похож на исполняемый файл Windows (нет сигнатуры MZ).'
        }
    } finally {
        $stream.Dispose()
    }
} finally {
    $zipCheck.Dispose()
}

$hash = Get-Sha256Hex $zipPath
$size = (Get-Item -LiteralPath $zipPath).Length
[System.IO.File]::WriteAllText($hashPath, "$hash  $zipName`n", (New-Object System.Text.UTF8Encoding($false)))

Copy-Item -LiteralPath $iconSource -Destination $iconOut -Force
Add-Type -AssemblyName System.Drawing
$iconImage = [System.Drawing.Image]::FromFile($iconOut)
try {
    if ($iconImage.Width -ne 256 -or $iconImage.Height -ne 256) {
        Fail "Иконка каталога должна быть 256x256, а сейчас $($iconImage.Width)x$($iconImage.Height)."
    }
} finally {
    $iconImage.Dispose()
}

$builtAt = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
$manifest = [ordered]@{
    schema         = 1
    origin         = 'local-build'
    package_id     = 'rustypad'
    version        = $version
    tag            = "v$version"
    executable     = 'rustypad.exe'
    architecture   = 'x64'
    target         = 'x86_64-pc-windows-msvc'
    package_file   = $zipName
    size           = $size
    sha256         = $hash
    icon_file      = 'rustypad-256.png'
    built_at       = $builtAt
    note           = 'Local build for development and testing only. The official catalog package must be built and attached by the public GitHub Actions release workflow from the version tag.'
}
$manifestJson = $manifest | ConvertTo-Json -Depth 4
[System.IO.File]::WriteAllText($manifestPath, $manifestJson + "`n", (New-Object System.Text.UTF8Encoding($false)))
if (Test-Path -LiteralPath (Join-Path $dist 'release-metadata.json')) {
    Remove-Item -LiteralPath (Join-Path $dist 'release-metadata.json') -Force
}

$zipMb = [Math]::Round($size / 1MB, 2)
Write-Host ''
Write-Host 'Пакет для RustyFiles готов (локальная сборка).' -ForegroundColor Green
Write-Host "Архив:    $zipPath"
Write-Host "Размер:   $size байт ($zipMb МБ)"
Write-Host "SHA-256:  $hash"
Write-Host "Хеш-файл: $hashPath"
Write-Host "Иконка:   $iconOut"
Write-Host "Манифест: $manifestPath"
Write-Host ''
Write-Host 'Важно: это локальная сборка для тестов. Официальный пакет для каталога' -ForegroundColor Yellow
Write-Host 'должен собрать публичный GitHub Actions из тега версии (см. docs\RELEASE.md).' -ForegroundColor Yellow
Wait-IfNeeded
exit 0
