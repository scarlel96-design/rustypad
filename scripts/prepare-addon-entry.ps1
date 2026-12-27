# Builds the final addons.json entry and a minimal patch for RustyFiles only
# from a real public GitHub Actions release. Refuses local builds and verifies
# release provenance, version, file names, SHA-256 and size.
# Run after the public repository and release exist:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\prepare-addon-entry.ps1

param(
    [string]$Repository = '',
    [string]$Version = '',
    [string]$UpstreamAddonsUrl = 'https://raw.githubusercontent.com/gelenmedya/rustyfiles/main/addons.json'
)

. "$PSScriptRoot\common.ps1"
Set-Location -LiteralPath $ProjectRoot

Write-Title 'rustypad: подготовка записи addons.json по публичному релизу'

if (-not $Version) {
    $cargoToml = Get-Content -Raw -LiteralPath (Join-Path $ProjectRoot 'Cargo.toml')
    if ($cargoToml -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
        Fail 'Не удалось определить версию из Cargo.toml.'
    }
    $Version = $Matches[1]
}
$tag = "v$Version"

if (-not $Repository) {
    $remote = ''
    $previousEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $remote = (& git remote get-url origin 2>$null)
        if ($LASTEXITCODE -ne 0) { $remote = '' }
    } catch {
        $remote = ''
    } finally {
        $ErrorActionPreference = $previousEap
    }
    if ($remote -match 'github\.com[:/]([^/]+/[^/]+?)(\.git)?$') {
        $Repository = $Matches[1]
    }
}
if ($Repository -notmatch '^[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+$') {
    Fail @'
Не удалось определить публичный GitHub-репозиторий.
Сначала создайте публичный репозиторий и привяжите remote origin, либо передайте:
  -Repository "владелец/rustypad"
'@
}
$owner = ($Repository -split '/')[0]
$source = "https://github.com/$Repository"
$zipName = "rustypad-$Version-x64.zip"
$shaName = "$zipName.sha256"
$metaName = 'release-metadata.json'
$iconName = 'rustypad-256.png'

$tmp = Join-Path $ProjectRoot ('dist\_entry_tmp_' + [System.Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $tmp -Force | Out-Null
try {
    $ProgressPreference = 'SilentlyContinue'
    try {
        [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.SecurityProtocolType]::Tls12
    } catch { }

    Write-Step "Получение данных релиза $tag из https://github.com/$Repository"
    $headers = @{ 'User-Agent' = 'rustypad-addon-check'; 'Accept' = 'application/vnd.github+json' }
    try {
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repository/releases/tags/$tag" -Headers $headers -UseBasicParsing
    } catch {
        Fail @"
Не удалось получить публичный релиз $tag репозитория $Repository.
Проверьте, что репозиторий публичный, тег $tag отправлен, а workflow Release
успешно завершился и создал релиз. Подробности: $($_.Exception.Message)
"@
    }
    if ($release.draft -or $release.prerelease) {
        Fail "Релиз $tag является черновиком или предрелизом; нужен обычный публичный релиз."
    }
    if ($release.tag_name -ne $tag) {
        Fail "Тег релиза ($($release.tag_name)) не совпадает с $tag."
    }
    $authorLogin = $release.author.login
    if ($authorLogin -ne 'github-actions[bot]') {
        Fail "Релиз создан не GitHub Actions (автор: $authorLogin). Нужен релиз, созданный workflow из тега."
    }

    $assetsByName = @{}
    foreach ($asset in $release.assets) { $assetsByName[$asset.name] = $asset }
    $needed = @($zipName, $shaName, $metaName, $iconName)
    foreach ($name in $needed) {
        if (-not $assetsByName.ContainsKey($name)) {
            Fail "В релизе $tag нет обязательного файла $name."
        }
        $asset = $assetsByName[$name]
        if ($asset.uploader.login -ne 'github-actions[bot]') {
            Fail "Файл $name загружен не GitHub Actions (загрузил: $($asset.uploader.login))."
        }
        $expectedUrl = "https://github.com/$Repository/releases/download/$tag/$name"
        if ($asset.browser_download_url -ne $expectedUrl) {
            Fail "Неожиданный адрес файла $name`: $($asset.browser_download_url). Ожидался $expectedUrl."
        }
    }

    Write-Step 'Скачивание метаданных CI и архива для проверки'
    $metaPath = Join-Path $tmp $metaName
    Invoke-WebRequest -Uri $assetsByName[$metaName].browser_download_url -OutFile $metaPath -UseBasicParsing -Headers @{ 'User-Agent' = 'rustypad-addon-check' }
    $meta = Get-Content -Raw -LiteralPath $metaPath | ConvertFrom-Json

    $why = New-Object System.Collections.ArrayList
    if ($meta.origin -ne 'github-actions') { [void]$why.Add('origin не github-actions') }
    if ($meta.repository -ne $Repository) { [void]$why.Add("repository=$($meta.repository)") }
    if ($meta.tag -ne $tag) { [void]$why.Add("tag=$($meta.tag)") }
    if ($meta.version -ne $Version) { [void]$why.Add("version=$($meta.version)") }
    if ($meta.package_file -ne $zipName) { [void]$why.Add("package_file=$($meta.package_file)") }
    if ($meta.commit -notmatch '^[0-9a-f]{40}$') { [void]$why.Add('commit не 40 hex-символов') }
    if ($meta.run_url -notmatch "^https://github\.com/$([regex]::Escape($Repository))/actions/runs/\d+") { [void]$why.Add("run_url=$($meta.run_url)") }
    if ($meta.sha256 -notmatch '^[0-9a-f]{64}$') { [void]$why.Add('sha256 в метаданных не 64 hex-символа') }
    if ([int64]$meta.size -le 0) { [void]$why.Add('size в метаданных <= 0') }
    if ($why.Count -gt 0) {
        Fail ('Метаданные CI не прошли проверку: ' + ($why -join '; '))
    }

    $zipPath = Join-Path $tmp $zipName
    Invoke-WebRequest -Uri $assetsByName[$zipName].browser_download_url -OutFile $zipPath -UseBasicParsing -Headers @{ 'User-Agent' = 'rustypad-addon-check' }
    $zipSize = (Get-Item -LiteralPath $zipPath).Length
    if ($zipSize -ne [int64]$meta.size) {
        Fail "Размер скачанного архива ($zipSize) не совпадает с метаданными CI ($($meta.size))."
    }
    if ($assetsByName[$zipName].size -ne $zipSize) {
        Fail "Размер архива в GitHub Release не совпадает с метаданными CI."
    }
    $actualHash = Get-Sha256Hex $zipPath
    if ($actualHash -ne $meta.sha256) {
        Fail "SHA-256 скачанного архива ($actualHash) не совпадает с метаданными CI ($($meta.sha256))."
    }

    $shaPath = Join-Path $tmp $shaName
    Invoke-WebRequest -Uri $assetsByName[$shaName].browser_download_url -OutFile $shaPath -UseBasicParsing -Headers @{ 'User-Agent' = 'rustypad-addon-check' }
    $shaLine = ((Get-Content -Raw -LiteralPath $shaPath).Trim() -split '\s+')
    if ($shaLine.Count -lt 2 -or $shaLine[0] -ne $actualHash -or $shaLine[1] -ne $zipName) {
        Fail 'Файл .sha256 в релизе не совпадает с контрольной суммой архива.'
    }

    # Check the archive contents too: only the four expected root files
    # (LICENSE, README.md, THIRD_PARTY_NOTICES.md, rustypad.exe), no nested
    # paths, extra/personal files, and rustypad.exe starts with the MZ header.
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $expectedZipNames = @('LICENSE', 'README.md', 'THIRD_PARTY_NOTICES.md', 'rustypad.exe') | Sort-Object
    $zip = [System.IO.Compression.ZipFile]::OpenRead($zipPath)
    try {
        $zipEntries = @($zip.Entries)
        $names = @($zipEntries | ForEach-Object { $_.FullName.Replace('\', '/') })
        $exeEntry = $zipEntries | Where-Object { $_.FullName.Replace('\', '/') -eq 'rustypad.exe' } | Select-Object -First 1
        $exeMagic = $null
        if ($exeEntry) {
            $entryStream = $exeEntry.Open()
            try {
                $first = New-Object byte[] 2
                $readBytes = $entryStream.Read($first, 0, 2)
                if ($readBytes -eq 2) { $exeMagic = $first }
            } finally {
                $entryStream.Dispose()
            }
        }
    } finally {
        $zip.Dispose()
    }
    $nestedNames = @($names | Where-Object { $_ -match '[/\\]' })
    if ($nestedNames.Count -gt 0) {
        Fail ('В публичном архиве есть вложенные пути: ' + ($nestedNames -join ', ') + '. Ожидаются только файлы в корне архива.')
    }
    if ($names -notcontains 'rustypad.exe') {
        Fail 'В публичном архиве нет rustypad.exe в корне.'
    }
    $zipDiff = @(Compare-Object -ReferenceObject $expectedZipNames -DifferenceObject ($names | Sort-Object))
    if ($zipDiff.Count -gt 0) {
        $zipDiffText = ($zipDiff | ForEach-Object { "$($_.InputObject) ($($_.SideIndicator))" }) -join ', '
        Fail ('Состав публичного архива не совпадает с ожидаемым (ровно LICENSE, README.md, THIRD_PARTY_NOTICES.md, rustypad.exe). Отличия: ' + $zipDiffText + '; <= ожидался, но отсутствует, => лишний файл.')
    }
    if (-not $exeMagic -or $exeMagic[0] -ne 0x4D -or $exeMagic[1] -ne 0x5A) {
        Fail 'Файл rustypad.exe в публичном архиве не похож на исполняемый файл Windows (нет сигнатуры MZ).'
    }

    $iconPath = Join-Path $tmp $iconName
    Invoke-WebRequest -Uri $assetsByName[$iconName].browser_download_url -OutFile $iconPath -UseBasicParsing -Headers @{ 'User-Agent' = 'rustypad-addon-check' }
    Add-Type -AssemblyName System.Drawing
    try {
        $img = [System.Drawing.Image]::FromFile($iconPath)
        try {
            if ($img.Width -ne 256 -or $img.Height -ne 256) {
                Fail "Иконка в релизе не 256x256 ($($img.Width)x$($img.Height))."
            }
        } finally { $img.Dispose() }
    } catch {
        Fail "Не удалось прочитать иконку из релиза: $($_.Exception.Message)"
    }

    Write-Step 'Формирование записи каталога и минимального патча'
    $entry = [ordered]@{
        id           = 'rustypad'
        name         = 'rustypad'
        version      = $Version
        license      = 'MIT'
        by           = 'community'
        author       = $owner
        experimental = $true
        source       = $source
        files        = [ordered]@{
            x64 = [ordered]@{
                url    = $assetsByName[$zipName].browser_download_url
                sha256 = $actualHash
                size   = $zipSize
            }
        }
        icon         = $assetsByName[$iconName].browser_download_url
        summary      = "A lightweight, native plain-text editor for Windows that follows RustyFiles' look."
        description  = "rustypad opens, edits and saves UTF-8 plain text with safe atomic saves, external-change detection, undo and redo, and unsaved-change prompts. It is an independent community add-on for RustyFiles: by default it follows look.json live (light, dark and Black themes, colours, accent, interface font and text size, language, and Solid, Mica, Mica Alt, Acrylic or HyperGlass window materials) and falls back to Windows' system look when started on its own. HyperGlass uses RustyFiles' rf-glass engine; when a material is unavailable it falls back to Acrylic or Solid. rustypad sends nothing over the network, has no telemetry, ads, accounts or self-updater, and makes no registry or system changes; settings and local recovery snapshots stay in %APPDATA%\\rustypad and %LOCALAPPDATA%\\rustypad. Local recovery protects unsaved text if the process is ended during an update or removal. The program is unsigned."
        usage        = "Install it, then press Open to start an empty document. rustypad also opens a file path passed on the command line. Settings are in %APPDATA%\\rustypad\\settings.json: Follow RustyFiles (default) or a local light/dark/Black theme; Word Wrap is in the View menu. Unsaved text is kept for local recovery if the process is ended before saving."
        screenshots  = @(
            "https://raw.githubusercontent.com/$Repository/$tag/docs/screenshots/rustypad-light.png",
            "https://raw.githubusercontent.com/$Repository/$tag/docs/screenshots/rustypad-dark.png",
            "https://raw.githubusercontent.com/$Repository/$tag/docs/screenshots/rustypad-black.png",
            "https://raw.githubusercontent.com/$Repository/$tag/docs/screenshots/rustypad-glass.png"
        )
    }

    $dist = Join-Path $ProjectRoot 'dist'
    New-Item -ItemType Directory -Path $dist -Force | Out-Null
    $entryPath = Join-Path $dist 'addons-entry.json'
    $entryJson = $entry | ConvertTo-Json -Depth 8
    [System.IO.File]::WriteAllText($entryPath, $entryJson + "`n", (New-Object System.Text.UTF8Encoding($false)))

    # Fetch upstream addons.json and insert the entry at the end (the place
    # required by upstream docs/addons.md), keeping every existing entry intact.
    $upstreamPath = Join-Path $tmp 'upstream-addons.json'
    Invoke-WebRequest -Uri $UpstreamAddonsUrl -OutFile $upstreamPath -UseBasicParsing -Headers @{ 'User-Agent' = 'rustypad-addon-check' }
    $rawBytes = [System.IO.File]::ReadAllBytes($upstreamPath)
    $raw = [System.Text.Encoding]::UTF8.GetString($rawBytes)
    $upstreamObj = $raw | ConvertFrom-Json
    $oldCount = @($upstreamObj.addons).Count
    if ($oldCount -lt 1) { Fail 'Не удалось прочитать список addons.json RustyFiles.' }

    $entryLines = (($entryJson -replace "`r`n", "`n") -split "`n") | ForEach-Object { '    ' + $_ }
    $indentedEntry = ($entryLines -join "`n")
    $closeIndex = $raw.LastIndexOf(']')
    if ($closeIndex -lt 0) { Fail 'addons.json RustyFiles имеет неожиданный формат (нет закрывающей скобки).' }
    $before = $raw.Substring(0, $closeIndex)
    $after = $raw.Substring($closeIndex)
    $trimmed = $before.TrimEnd()
    if (-not $trimmed.EndsWith('}')) { Fail 'addons.json RustyFiles имеет неожиданный формат (последний элемент не объект).' }
    $trail = $before.Substring($trimmed.Length)
    $newRaw = $trimmed + ",`n" + $indentedEntry + $trail + $after
    $newObj = $newRaw | ConvertFrom-Json
    if (@($newObj.addons).Count -ne $oldCount + 1) { Fail 'После вставки количество записей каталога не увеличилось на одну.' }
    for ($i = 0; $i -lt $oldCount; $i++) {
        if (($upstreamObj.addons[$i] | ConvertTo-Json -Depth 8) -ne ($newObj.addons[$i] | ConvertTo-Json -Depth 8)) {
            Fail 'Существующие записи каталога изменились (это недопустимо).'
        }
    }
    $last = $newObj.addons[$oldCount]
    if ($last.id -ne 'rustypad' -or $last.version -ne $Version -or $last.files.x64.sha256 -ne $actualHash) {
        Fail 'Добавленная запись не совпадает с проверенной.'
    }

    $newPath = Join-Path $dist 'addons.json.new'
    [System.IO.File]::WriteAllText($newPath, $newRaw, (New-Object System.Text.UTF8Encoding($false)))

    # Minimal unified patch against upstream addons.json.
    $patchDir = Join-Path $tmp 'patch'
    New-Item -ItemType Directory -Path (Join-Path $patchDir 'a') -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $patchDir 'b') -Force | Out-Null
    [System.IO.File]::WriteAllText((Join-Path $patchDir 'a\addons.json'), $raw, (New-Object System.Text.UTF8Encoding($false)))
    [System.IO.File]::WriteAllText((Join-Path $patchDir 'b\addons.json'), $newRaw, (New-Object System.Text.UTF8Encoding($false)))
    $patchText = ''
    $gitDiffExit = -1
    $previousEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $patchText = (& git -c core.autocrlf=false -C $patchDir diff --no-index --no-prefix --unified=3 -- a/addons.json b/addons.json 2>$null) -join "`n"
        $gitDiffExit = $LASTEXITCODE
    } catch {
        $patchText = ''
        $gitDiffExit = -1
    } finally {
        $ErrorActionPreference = $previousEap
    }
    if ($gitDiffExit -ne 1 -or -not $patchText) {
        Fail 'Не удалось сформировать универсальный патч addons.json через git diff.'
    }
    $removedLines = @($patchText -split "`n" | Where-Object { $_ -match '^-[^-]' })
    if ($removedLines.Count -gt 0) {
        Fail 'Патч содержит удалённые строки; ожидается только добавление записи.'
    }
    $patchPath = Join-Path $dist 'addons.patch'
    [System.IO.File]::WriteAllText($patchPath, $patchText + "`n", (New-Object System.Text.UTF8Encoding($false)))

    Write-Host ''
    Write-Host 'Готово. Запись и патч созданы только из публичного релиза GitHub Actions.' -ForegroundColor Green
    Write-Host "  Запись:  $entryPath"
    Write-Host "  Патч:    $patchPath"
    Write-Host "  Версия:  $Version (тег $tag)"
    Write-Host "  Архив:   $zipName ($zipSize байт)"
    Write-Host "  SHA-256: $actualHash"
    Write-Host "  CI run:  $($meta.run_url)"
    Write-Host ''
    Write-Host 'Дальше: проверьте тестовую установку через настоящий RustyFiles (ручной чек-лист),' -ForegroundColor Yellow
    Write-Host 'затем оформите PR в gelenmedya/rustyfiles по docs\ADDON_SUBMISSION.md.' -ForegroundColor Yellow
} finally {
    if (Test-Path -LiteralPath $tmp) { Remove-Item -LiteralPath $tmp -Recurse -Force }
}
exit 0
