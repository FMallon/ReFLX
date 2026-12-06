set SCRIPT_DIR=%~dp0
set SCRIPT_NAME=windows_install.ps1

PowerShell -NoProfile -ExecutionPolicy Bypass -Command "& {Start-Process PowerShell -ArgumentList '-NoExit -NoProfile -ExecutionPolicy Bypass -File \"%SCRIPT_DIR%%SCRIPT_NAME%\"' -verb RunAs}"

pause