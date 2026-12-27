# Shared helpers for rustypad owner scripts (Windows PowerShell 5.1+ compatible).

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

try {
    [Console]::OutputEncoding = [System.Text.Encoding]::UTF8
    $OutputEncoding = [System.Text.Encoding]::UTF8
} catch {
    # Console encoding is best-effort; scripts still work with the default code page.
}

$script:ProjectRoot = Split-Path -Parent $PSScriptRoot

# Pinned cargo-audit version shared by the CI workflows and owner scripts.
$script:RequiredCargoAuditVersion = '0.23.0'

function Write-Title {
    param([string]$Message)
    Write-Host ''
    Write-Host "== $Message ==" -ForegroundColor Cyan
}

function Write-Step {
    param([string]$Message)
    Write-Host "  -> $Message" -ForegroundColor Cyan
}

function Write-Ok {
    param([string]$Message)
    Write-Host "  [OK] $Message" -ForegroundColor Green
}

function Write-Info {
    param([string]$Message)
    Write-Host "  $Message"
}

function Write-WarnLine {
    param([string]$Message)
    Write-Host "  [!] $Message" -ForegroundColor Yellow
}

function Wait-IfNeeded {
    param([string]$Message = 'Нажмите Enter, чтобы закрыть окно')
    if ($env:RUSTYPAD_NO_PAUSE -ne '1') {
        Read-Host $Message | Out-Null
    }
}

function Fail {
    param([string]$Message)
    Write-Host ''
    Write-Host "[ОШИБКА] $Message" -ForegroundColor Red
    Write-Host ''
    Wait-IfNeeded
    exit 1
}

function Get-Sha256Hex {
    param([string]$Path)
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try {
        $stream = [System.IO.File]::OpenRead($Path)
        try {
            $bytes = $sha.ComputeHash($stream)
        } finally {
            $stream.Dispose()
        }
    } finally {
        $sha.Dispose()
    }
    return ([System.BitConverter]::ToString($bytes) -replace '-', '').ToLowerInvariant()
}

function Find-CargoAudit {
    # Prefer the binary installed by 'cargo install' (the location setup.ps1
    # updates); fall back to PATH.
    $candidate = Join-Path $env:USERPROFILE '.cargo\bin\cargo-audit.exe'
    if (Test-Path -LiteralPath $candidate) { return $candidate }
    $command = Get-Command 'cargo-audit' -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    return $null
}

# Version printed by the cargo-audit.exe binary itself ('cargo-audit 0.23.0'),
# without the 'cargo-audit-audit 0.23.0' prefix that 'cargo audit --version'
# adds. Returns $null when the binary is missing or prints anything else.
function Get-CargoAuditVersion {
    param([string]$Path)
    if (-not $Path -or -not (Test-Path -LiteralPath $Path)) { return $null }
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $lines = @(& $Path --version 2>&1 | ForEach-Object { "$_" })
        $code = $LASTEXITCODE
    } catch {
        $lines = @()
        $code = 1
    } finally {
        $ErrorActionPreference = $previous
    }
    if ($code -ne 0) { return $null }
    $text = ($lines -join "`n").Trim()
    if ($text -match '^cargo-audit\s+(\S+)$') { return $Matches[1] }
    return $null
}

function Invoke-Check {
    param(
        [string]$Title,
        [string]$Exe,
        [string[]]$Arguments
    )
    Write-Host ''
    Write-Host ">> $Title" -ForegroundColor Cyan
    & $Exe @Arguments
    if ($LASTEXITCODE -ne 0) {
        Write-Host "   ПРОВАЛЕНО (код $LASTEXITCODE)" -ForegroundColor Red
        return $false
    }
    Write-Host '   пройдено' -ForegroundColor Green
    return $true
}
