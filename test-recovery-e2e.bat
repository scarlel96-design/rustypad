@echo off
setlocal
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\test-recovery-e2e.ps1" %*
exit /b %ERRORLEVEL%
