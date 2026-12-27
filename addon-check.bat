@echo off
setlocal
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\addon-check.ps1" %*
exit /b %ERRORLEVEL%
