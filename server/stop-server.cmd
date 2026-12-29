@echo off
setlocal
if defined OVERPRIME_DRY_RUN (
    echo taskkill /IM overprime-local-server.exe /F
    exit /b 0
)
taskkill /IM overprime-local-server.exe /F
