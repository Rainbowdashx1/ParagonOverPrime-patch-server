@echo off
setlocal
if "%~1"=="" (
    echo Uso: %~nx0 RUTA\ParagonClient-Win64-Shipping.exe
    echo Restaura el respaldo RUTA\ParagonClient-Win64-Shipping.exe.original
    exit /b 1
)
set "TARGET=%~f1"
set "BACKUP=%TARGET%.original"

if not exist "%BACKUP%" (
    echo No existe la copia original: %BACKUP%
    exit /b 1
)

copy /y "%BACKUP%" "%TARGET%" >nul
if errorlevel 1 exit /b 1
echo Ejecutable original restaurado.
endlocal
