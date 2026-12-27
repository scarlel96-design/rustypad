# Checks and prepares the rustypad development environment.
# Run through setup.bat (double-click) or:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\setup.ps1

. "$PSScriptRoot\common.ps1"
Set-Location -LiteralPath $ProjectRoot

Write-Title 'rustypad: проверка окружения'

$missing = @()
foreach ($tool in @('git', 'rustup', 'cargo', 'rustc')) {
    $found = Get-Command $tool -ErrorAction SilentlyContinue
    if ($found) {
        Write-Ok "$tool найден: $($found.Source)"
    } else {
        Write-WarnLine "$tool не найден"
        $missing += $tool
    }
}

if ($missing.Count -gt 0) {
    Fail @"
Не найдены инструменты: $($missing -join ', ').
Установите Git (https://git-scm.com/download/win) и Rust через официальный rustup (https://rustup.rs).
После установки закройте и снова откройте окно/компьютер и повторите setup.bat.
"@
}

Write-Step 'Проверка версии Git'
& git --version
if ($LASTEXITCODE -ne 0) { Fail 'Git установлен, но не запускается. Переустановите Git с https://git-scm.com/download/win.' }

# Read the pinned toolchain channel from rust-toolchain.toml.
$channel = '1.100.0'
$toolchainFile = Join-Path $ProjectRoot 'rust-toolchain.toml'
if (Test-Path -LiteralPath $toolchainFile) {
    $content = Get-Content -Raw -LiteralPath $toolchainFile
    if ($content -match 'channel\s*=\s*"([^"]+)"') { $channel = $Matches[1] }
}
Write-Info "Целевая версия Rust: $channel"

$installedToolchains = (& rustup toolchain list 2>&1) -join "`n"
if ($installedToolchains -notmatch [regex]::Escape($channel)) {
    Write-Step "Установка toolchain $channel (официальный rustup, без прав администратора)"
    & rustup toolchain install $channel --profile minimal --component rustfmt --component clippy --target x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) {
        Fail "Не удалось установить Rust $channel. Проверьте подключение к интернету и повторите setup.bat."
    }
}
Write-Ok "Rust $channel установлен"

foreach ($component in @('rustfmt', 'clippy')) {
    $components = (& rustup component list --installed --toolchain $channel 2>&1) -join "`n"
    if ($components -notmatch "(?m)^$component-") {
        Write-Step "Добавление компонента $component"
        & rustup component add $component --toolchain $channel
        if ($LASTEXITCODE -ne 0) { Fail "Не удалось установить компонент Rust $component." }
    }
}
Write-Ok 'Компоненты rustfmt и clippy доступны'

Write-Step 'Проверка компилятора и компоновщика Microsoft C++ (пробная сборка)'
$probeDir = Join-Path ([System.IO.Path]::GetTempPath()) ("rustypad-linkcheck-" + [System.Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $probeDir | Out-Null
$probeSource = Join-Path $probeDir 'linkcheck.rs'
$probeExe = Join-Path $probeDir 'linkcheck.exe'
Set-Content -LiteralPath $probeSource -Value 'fn main() { println!("ok"); }' -Encoding ASCII
$probeOutput = $null
try {
    $probeOutput = (& rustc $probeSource -o $probeExe 2>&1) -join "`n"
    $probeCode = $LASTEXITCODE
} catch {
    $probeOutput = $_.Exception.Message
    $probeCode = 1
}
if ($probeCode -ne 0) {
    Remove-Item -LiteralPath $probeDir -Recurse -Force -ErrorAction SilentlyContinue
    Fail @"
Rust установлен, но не может собрать программу для Windows: не найден компоновщик Microsoft C++ (link.exe).
Что сделать:
  1. Скачайте официальный установщик: https://visualstudio.microsoft.com/visual-cpp-build-tools/
  2. Запустите его, отметьте компонент "Разработка классических приложений на C++" (Desktop development with C++) и установите.
  3. Снова запустите setup.bat.
Это единственный шаг, для которого Windows попросит права администратора.
Техническая подсказка: $probeOutput
"@
}
Remove-Item -LiteralPath $probeDir -Recurse -Force -ErrorAction SilentlyContinue
Write-Ok 'Компилятор Rust и компоновщик MSVC работают'

Write-Step 'Загрузка зависимостей проекта (cargo fetch --locked)'
& cargo fetch --locked
if ($LASTEXITCODE -ne 0) { Fail 'Не удалось загрузить зависимости. Проверьте интернет и повторите setup.bat.' }
Write-Ok 'Зависимости загружены'

$audit = Find-CargoAudit
$auditVersion = $null
if ($audit) { $auditVersion = Get-CargoAuditVersion $audit }
if ($auditVersion -ne $RequiredCargoAuditVersion) {
    if ($audit) {
        if ($auditVersion) {
            Write-WarnLine "Найден cargo-audit версии $auditVersion, нужна версия $RequiredCargoAuditVersion. Устанавливаю нужную версию."
        } else {
            Write-WarnLine "Найден cargo-audit, но версию определить не удалось (нужна $RequiredCargoAuditVersion). Устанавливаю нужную версию."
        }
    }
    Write-Step "Установка cargo-audit $RequiredCargoAuditVersion (проверка зависимостей на уязвимости; может занять несколько минут)"
    & cargo install cargo-audit --locked --version $RequiredCargoAuditVersion --force
    if ($LASTEXITCODE -ne 0) {
        Fail "Не удалось установить cargo-audit $RequiredCargoAuditVersion. Выполните вручную: cargo install cargo-audit --locked --version $RequiredCargoAuditVersion --force"
    }
    $audit = Find-CargoAudit
    $auditVersion = $null
    if ($audit) { $auditVersion = Get-CargoAuditVersion $audit }
}
if (-not $audit -or $auditVersion -ne $RequiredCargoAuditVersion) {
    Fail "cargo-audit $RequiredCargoAuditVersion не найден после установки. Перезапустите setup.bat или перезагрузите компьютер."
}
Write-Ok "cargo-audit $auditVersion доступен: $audit"

Write-Host ''
& rustc --version
& cargo --version
& git --version
Write-Host ''
Write-Host 'Окружение готово. Теперь можно запустить run.bat.' -ForegroundColor Green
Wait-IfNeeded
