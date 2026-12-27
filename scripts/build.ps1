# Builds the optimized release executable.
# Run through build.bat (double-click) or:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build.ps1

. "$PSScriptRoot\common.ps1"
Set-Location -LiteralPath $ProjectRoot

Write-Title 'rustypad: release-сборка'
Write-Step 'cargo build --release --locked'
& cargo build --release --locked
if ($LASTEXITCODE -ne 0) {
    Fail 'Release-сборка не удалась. Посмотрите сообщения выше.'
}

$exe = Join-Path $ProjectRoot 'target\release\rustypad.exe'
if (-not (Test-Path -LiteralPath $exe)) {
    Fail "Release-сборка завершилась, но файл не найден: $exe"
}

$sizeMb = [Math]::Round((Get-Item -LiteralPath $exe).Length / 1MB, 2)
Write-Host ''
Write-Host 'Готово.' -ForegroundColor Green
Write-Host "Файл: $exe"
Write-Host "Размер: $sizeMb МБ"
Write-Host 'Этот файл можно запускать напрямую (двойным щелчком).'
Wait-IfNeeded
exit 0
