# Runs all automatic checks: formatting, compile, lints, tests, debug and
# release builds, and the dependency vulnerability scan.
# Run through check.bat (double-click) or:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\check.ps1

. "$PSScriptRoot\common.ps1"
Set-Location -LiteralPath $ProjectRoot

Write-Title 'rustypad: автоматические проверки'

$results = New-Object System.Collections.ArrayList

$ok = Invoke-Check 'Форматирование (cargo fmt --check)' 'cargo' @('fmt', '--all', '--', '--check')
[void]$results.Add(@('cargo fmt --check', $ok))

$ok = Invoke-Check 'Проверка компиляции (cargo check)' 'cargo' @('check', '--all-targets', '--locked')
[void]$results.Add(@('cargo check', $ok))

$ok = Invoke-Check 'Линтер Clippy (cargo clippy -D warnings)' 'cargo' @('clippy', '--all-targets', '--locked', '--', '-D', 'warnings')
[void]$results.Add(@('cargo clippy', $ok))

$ok = Invoke-Check 'Автоматические тесты (cargo test)' 'cargo' @('test', '--locked')
[void]$results.Add(@('cargo test', $ok))

$ok = Invoke-Check 'Отладочная сборка (cargo build)' 'cargo' @('build', '--locked')
[void]$results.Add(@('cargo build', $ok))

$ok = Invoke-Check 'Release-сборка (cargo build --release)' 'cargo' @('build', '--release', '--locked')
[void]$results.Add(@('cargo build --release', $ok))

$audit = Find-CargoAudit
if ($audit) {
    $auditVersion = Get-CargoAuditVersion $audit
    if ($auditVersion -eq $RequiredCargoAuditVersion) {
        $ok = Invoke-Check "Проверка зависимостей на уязвимости (cargo audit $auditVersion)" $audit @('audit')
        [void]$results.Add(@("cargo audit $auditVersion", $ok))
    } else {
        Write-Host ''
        Write-Host '>> Проверка зависимостей на уязвимости (cargo audit)' -ForegroundColor Cyan
        if ($auditVersion) {
            Write-Host "   ПРОВАЛЕНО: установлена версия cargo-audit $auditVersion, нужна $RequiredCargoAuditVersion. Запустите setup.bat." -ForegroundColor Red
        } else {
            Write-Host "   ПРОВАЛЕНО: не удалось определить версию cargo-audit (нужна $RequiredCargoAuditVersion). Запустите setup.bat." -ForegroundColor Red
        }
        [void]$results.Add(@('cargo audit (неверная версия)', $false))
    }
} else {
    Write-Host ''
    Write-Host '>> Проверка зависимостей на уязвимости (cargo audit)' -ForegroundColor Cyan
    Write-Host '   ПРОВАЛЕНО: cargo-audit не установлен. Запустите setup.bat.' -ForegroundColor Red
    [void]$results.Add(@('cargo audit (не установлен)', $false))
}

$failed = @($results | Where-Object { -not $_[1] })
Write-Host ''
Write-Host '---------------- ИТОГ ----------------' -ForegroundColor Cyan
foreach ($item in $results) {
    if ($item[1]) {
        Write-Host ("  [OK]   " + $item[0]) -ForegroundColor Green
    } else {
        Write-Host ("  [FAIL] " + $item[0]) -ForegroundColor Red
    }
}
Write-Host '--------------------------------------' -ForegroundColor Cyan

if ($failed.Count -gt 0) {
    Fail "Проверки не пройдены: $($failed.Count). Исправьте причины, указанные выше, и запустите check.bat снова."
}

Write-Host ''
Write-Host 'Все автоматические проверки пройдены.' -ForegroundColor Green
Wait-IfNeeded
exit 0
