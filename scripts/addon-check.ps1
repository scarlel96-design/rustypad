# Simple readiness check for the rustypad add-on package.
# Run through addon-check.bat (double-click) or:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\addon-check.ps1

. "$PSScriptRoot\common.ps1"
Set-Location -LiteralPath $ProjectRoot

Write-Title 'rustypad: проверка готовности аддона'

$cargoToml = Get-Content -Raw -LiteralPath (Join-Path $ProjectRoot 'Cargo.toml')
if ($cargoToml -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
    Fail 'Не удалось определить версию из Cargo.toml.'
}
$version = $Matches[1]
$issues = New-Object System.Collections.ArrayList
$localChecks = New-Object System.Collections.ArrayList
$releaseChecks = New-Object System.Collections.ArrayList

function Add-Result {
    param($List, [string]$Name, [bool]$Ok, [string]$Detail)
    [void]$List.Add([pscustomobject]@{ Name = $Name; Ok = $Ok; Detail = $Detail })
    if (-not $Ok) { [void]$issues.Add("$Name`: $Detail") }
}

# 1. Required source and documentation files.
$requiredDocs = @(
    'AGENTS.md', 'README.md', 'LICENSE', 'THIRD_PARTY_NOTICES.md',
    'docs\ADDON_COMPLIANCE.md', 'docs\ADDON_SUBMISSION.md', 'docs\INTEGRATION.md',
    'docs\ARCHITECTURE.md',
    'docs\addons-entry.template.json', 'docs\upstream-addons.patch.template',
    'docs\screenshots\rustypad-light.png', 'docs\screenshots\rustypad-dark.png',
    'docs\screenshots\rustypad-black.png', 'docs\screenshots\rustypad-glass.png'
)
$missingDocs = @($requiredDocs | Where-Object { -not (Test-Path -LiteralPath (Join-Path $ProjectRoot $_)) })
Add-Result $localChecks 'Документация и исходники' ($missingDocs.Count -eq 0) $(if ($missingDocs.Count -eq 0) { 'все обязательные файлы на месте' } else { 'нет: ' + ($missingDocs -join ', ') })

# 2. Icon 256x256.
$iconPath = Join-Path $ProjectRoot 'assets\icon-256.png'
$iconOk = $false
$iconDetail = 'нет файла'
if (Test-Path -LiteralPath $iconPath) {
    Add-Type -AssemblyName System.Drawing
    $img = [System.Drawing.Image]::FromFile($iconPath)
    try {
        $iconOk = ($img.Width -eq 256 -and $img.Height -eq 256)
        $iconDetail = "$($img.Width)x$($img.Height)"
    } finally {
        $img.Dispose()
    }
}
Add-Result $localChecks 'Иконка 256x256 PNG' $iconOk $iconDetail

# 3. Local package and ZIP structure.
$zipName = "rustypad-$version-x64.zip"
$zipPath = Join-Path $ProjectRoot "dist\$zipName"
$hashPath = "$zipPath.sha256"
$manifestPath = Join-Path $ProjectRoot 'dist\package-manifest.json'
$zipOk = $false
$hash = ''
$size = 0
if (-not (Test-Path -LiteralPath $zipPath)) {
    Add-Result $localChecks 'Локальный пакет' $false "нет dist\$zipName — запустите package.bat"
} else {
    $size = (Get-Item -LiteralPath $zipPath).Length
    $hash = Get-Sha256Hex $zipPath
    $details = New-Object System.Collections.ArrayList
    $ok = $true
    $expected = @('LICENSE', 'README.md', 'THIRD_PARTY_NOTICES.md', 'rustypad.exe') | Sort-Object
    try {
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $zip = [System.IO.Compression.ZipFile]::OpenRead($zipPath)
        try {
            $names = @($zip.Entries | ForEach-Object { $_.FullName.Replace('\', '/') })
        } finally {
            $zip.Dispose()
        }
        if ($names -notcontains 'rustypad.exe') { $ok = $false; [void]$details.Add('нет rustypad.exe в корне ZIP') }
        if (@($names | Where-Object { $_ -match '[/\\]' }).Count -gt 0) { $ok = $false; [void]$details.Add('есть вложенные пути') }
        $diff = Compare-Object -ReferenceObject $expected -DifferenceObject ($names | Sort-Object)
        if ($diff) { $ok = $false; [void]$details.Add('состав ZIP отличается от ожидаемого') }
    } catch {
        $ok = $false
        [void]$details.Add("ZIP не читается: $($_.Exception.Message)")
    }
    if (Test-Path -LiteralPath $hashPath) {
        $expectedLine = "$hash  $zipName"
        $actualLine = (Get-Content -Raw -LiteralPath $hashPath).Trim()
        if ($actualLine -ne $expectedLine) { $ok = $false; [void]$details.Add('файл .sha256 не совпадает с архивом') }
    } else {
        $ok = $false
        [void]$details.Add('нет файла .sha256')
    }
    if (Test-Path -LiteralPath $manifestPath) {
        try {
            $pm = Get-Content -Raw -LiteralPath $manifestPath | ConvertFrom-Json
            if ($pm.sha256 -ne $hash -or [int64]$pm.size -ne [int64]$size -or $pm.package_file -ne $zipName -or $pm.origin -ne 'local-build') {
                $ok = $false
                [void]$details.Add('package-manifest.json не совпадает с архивом или не помечен как локальный')
            }
        } catch {
            $ok = $false
            [void]$details.Add('package-manifest.json повреждён')
        }
    } else {
        $ok = $false
        [void]$details.Add('нет package-manifest.json')
    }
    $zipOk = $ok
    Add-Result $localChecks 'Локальный пакет и структура ZIP' $ok $(if ($ok) { "$zipName, $size байт" } else { $details -join '; ' })
}

# 4. CI release metadata (present only after a public GitHub Actions release).
$releaseMeta = $null
$releaseMetaPath = Join-Path $ProjectRoot 'dist\release-metadata.json'
if (Test-Path -LiteralPath $releaseMetaPath) {
    try {
        $rm = Get-Content -Raw -LiteralPath $releaseMetaPath | ConvertFrom-Json
        $ok = $true
        $why = New-Object System.Collections.ArrayList
        if ($rm.origin -ne 'github-actions') { $ok = $false; [void]$why.Add('origin не github-actions') }
        if ($rm.repository -notmatch '^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$') { $ok = $false; [void]$why.Add('repository не указан') }
        if ($rm.tag -ne "v$version" -or $rm.version -ne $version) { $ok = $false; [void]$why.Add('версия или тег не совпадают') }
        if ($rm.commit -notmatch '^[0-9a-f]{40}$') { $ok = $false; [void]$why.Add('commit не указан') }
        if ($rm.run_url -notmatch '^https://github\.com/') { $ok = $false; [void]$why.Add('run_url не указан') }
        if ($rm.package_file -ne $zipName) { $ok = $false; [void]$why.Add('имя архива не совпадает') }
        if ($zipOk) {
            if ($rm.sha256 -ne $hash) { $ok = $false; [void]$why.Add('SHA-256 не совпадает с локальным архивом') }
            if ([int64]$rm.size -ne [int64]$size) { $ok = $false; [void]$why.Add('размер не совпадает с локальным архивом') }
        }
        if ($ok) { $releaseMeta = $rm }
        Add-Result $releaseChecks 'Метаданные CI-релиза' $ok $(if ($ok) { "тег $($rm.tag), коммит $($rm.commit)" } else { $why -join '; ' })
    } catch {
        Add-Result $releaseChecks 'Метаданные CI-релиза' $false 'dist\release-metadata.json повреждён'
    }
} else {
    Add-Result $releaseChecks 'Метаданные CI-релиза' $false 'нет dist\release-metadata.json (появится после публичного GitHub Actions релиза)'
}

# 5. Repository remote.
$remote = ''
try { $remote = (& git remote get-url origin 2>$null) } catch { $remote = '' }
if ($LASTEXITCODE -ne 0) { $remote = '' }
Add-Result $releaseChecks 'Публичный Git-репозиторий и remote origin' ([bool]($remote -match 'github\.com[:/][^/]+/rustypad')) $(if ($remote) { $remote } else { 'remote origin не настроен' })

# 6. Final catalog entry (generated after the public release).
$entryPath = Join-Path $ProjectRoot 'dist\addons-entry.json'
$entryOk = $false
if (Test-Path -LiteralPath $entryPath) {
    try {
        $entry = Get-Content -Raw -LiteralPath $entryPath | ConvertFrom-Json
        $ok = $true
        $why = New-Object System.Collections.ArrayList
        if ($entry.id -ne 'rustypad') { $ok = $false; [void]$why.Add('id') }
        if ($entry.name -ne 'rustypad') { $ok = $false; [void]$why.Add('name') }
        if ($entry.version -ne $version) { $ok = $false; [void]$why.Add('version') }
        if ($entry.license -ne 'MIT') { $ok = $false; [void]$why.Add('license') }
        if ($entry.by -ne 'community' -or -not $entry.author) { $ok = $false; [void]$why.Add('by/author') }
        if ($entry.source -notmatch '^https://github\.com/') { $ok = $false; [void]$why.Add('source') }
        if ($entry.icon -notmatch '^https://') { $ok = $false; [void]$why.Add('icon') }
        if ($entry.files.x64.sha256 -notmatch '^[0-9a-f]{64}$' -or [int64]$entry.files.x64.size -le 0) { $ok = $false; [void]$why.Add('files.x64') }
        if ($entry.files.x64.url -notmatch '^https://github\.com/.+/releases/download/') { $ok = $false; [void]$why.Add('files.x64.url') }
        if (-not $entry.summary -or -not $entry.description -or -not $entry.usage) { $ok = $false; [void]$why.Add('summary/description/usage') }
        if ($releaseMeta -and ($entry.files.x64.sha256 -ne $releaseMeta.sha256 -or [int64]$entry.files.x64.size -ne [int64]$releaseMeta.size)) {
            $ok = $false
            [void]$why.Add('хеш/размер записи не совпадает с CI-метаданными')
        }
        $entryOk = $ok -and ($null -ne $releaseMeta)
        Add-Result $releaseChecks 'Финальная запись каталога' $entryOk $(if ($entryOk) { 'dist\addons-entry.json готова' } elseif ($ok) { 'запись есть, но нет подтверждённых CI-метаданных' } else { $why -join '; ' })
    } catch {
        Add-Result $releaseChecks 'Финальная запись каталога' $false 'dist\addons-entry.json повреждён'
    }
} else {
    Add-Result $releaseChecks 'Финальная запись каталога' $false 'нет dist\addons-entry.json (создаётся scripts\prepare-addon-entry.ps1 после релиза)'
}

$patchOk = Test-Path -LiteralPath (Join-Path $ProjectRoot 'dist\addons.patch')
Add-Result $releaseChecks 'Патч для addons.json RustyFiles' $patchOk $(if ($patchOk) { 'dist\addons.patch готов' } else { 'нет dist\addons.patch (создаётся после релиза)' })

function Write-Section {
    param([string]$Title, $Items)
    Write-Host ''
    Write-Host $Title -ForegroundColor Cyan
    foreach ($item in $Items) {
        if ($item.Ok) {
            Write-Host ("  [PASS] " + $item.Name + " — " + $item.Detail) -ForegroundColor Green
        } else {
            Write-Host ("  [----] " + $item.Name + " — " + $item.Detail) -ForegroundColor Yellow
        }
    }
}

Write-Section 'Локальная готовность (этап A)' $localChecks
Write-Section 'Публичный релиз и каталог (этапы B и C)' $releaseChecks

$localOk = @($localChecks | Where-Object { -not $_.Ok }).Count -eq 0
$releaseOk = @($releaseChecks | Where-Object { -not $_.Ok }).Count -eq 0

Write-Host ''
Write-Host '----------------------------------------------' -ForegroundColor Cyan
if ($localOk) {
    Write-Host 'Этап A (Local Add-on Ready): локальные проверки пройдены.' -ForegroundColor Green
} else {
    Write-Host 'Этап A (Local Add-on Ready): есть замечания (см. выше).' -ForegroundColor Red
}
Write-Host 'Полные автоматические проверки запускаются через check.bat.' -ForegroundColor Gray
if ($releaseOk) {
    Write-Host 'Этапы B и C: метаданные CI и запись каталога присутствуют.' -ForegroundColor Green
    Write-Host 'Перед отправкой PR всё равно нужна ручная проверка в настоящем RustyFiles.' -ForegroundColor Yellow
} else {
    Write-Host 'Этапы B и C (Release Ready / Submission Ready): ещё не завершены —' -ForegroundColor Yellow
    Write-Host 'нужен публичный GitHub-репозиторий, тег и релиз из GitHub Actions.' -ForegroundColor Yellow
    Write-Host 'Пошаговая инструкция: docs\RELEASE.md (локальная инструкция владельца — docs\FIRST_RELEASE.md)' -ForegroundColor Yellow
}
Write-Host '----------------------------------------------' -ForegroundColor Cyan

Wait-IfNeeded
if (-not $localOk) { exit 1 }
exit 0
