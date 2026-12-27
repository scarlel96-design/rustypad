# Builds the debug executable and starts rustypad for manual testing.
# Extra arguments are passed to the application (for example a file path).
# Run through run.bat (double-click) or:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\run.ps1 [file]

param(
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]]$AppArgs
)

. "$PSScriptRoot\common.ps1"
Set-Location -LiteralPath $ProjectRoot

Write-Host 'Сборка отладочной версии rustypad...' -ForegroundColor Cyan
& cargo build --locked
if ($LASTEXITCODE -ne 0) {
    Fail 'Не удалось собрать rustypad. Запустите check.bat или посмотрите сообщения выше.'
}

$exe = Join-Path $ProjectRoot 'target\debug\rustypad.exe'
if (-not (Test-Path -LiteralPath $exe)) {
    Fail "Не найден собранный файл: $exe"
}

function ConvertTo-QuotedArgument {
    param([string]$Value)
    if ($Value.Length -eq 0) { return '""' }
    if ($Value -notmatch '[\s"]') { return $Value }
    $escaped = $Value -replace '(\\*)"', '$1$1\"'
    $escaped = $escaped -replace '(\\+)$', '$1$1'
    return '"' + $escaped + '"'
}

if ($AppArgs -and $AppArgs.Count -gt 0) {
    $argumentLine = ($AppArgs | ForEach-Object { ConvertTo-QuotedArgument $_ }) -join ' '
    Start-Process -FilePath $exe -ArgumentList $argumentLine | Out-Null
} else {
    Start-Process -FilePath $exe | Out-Null
}

Write-Host 'rustypad запущен.' -ForegroundColor Green
exit 0
