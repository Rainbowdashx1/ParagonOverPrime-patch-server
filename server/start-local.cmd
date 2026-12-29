@echo off
setlocal
set "LAUNCH=start"
if defined OVERPRIME_DRY_RUN set "LAUNCH=echo"
set "TUTORIAL_OPTION=--skip-tutorial"
if defined OVERPRIME_PLAY_TUTORIAL set "TUTORIAL_OPTION="
set "CUSTOM_STANDALONE_OPTION="
if defined OVERPRIME_CUSTOM_STANDALONE set "CUSTOM_STANDALONE_OPTION=--custom-standalone"
cd /d "%~dp0"

if "%~1"=="" (
    set "GAME_MAP=LV_Agolith_P"
) else (
    set "GAME_MAP=%~1"
)

set "ROUND_OPTIONS="
set "ROUND_TEAMS_FILE=state\front-19001\round-teams.json"
if exist "%ROUND_TEAMS_FILE%" (
    set "ROUND_OPTIONS=--round-teams-file %ROUND_TEAMS_FILE%"
    if not defined SPAWN_RANDOM_SEED set "SPAWN_RANDOM_SEED=0"
    if not defined SPAWN_SELECTION_RULE set "SPAWN_SELECTION_RULE=0"
    if not defined SPAWN_RANDOM_SKIP set "SPAWN_RANDOM_SKIP=0"
)
if not defined SPAWN_RANDOM_SEED if defined SPAWN_SELECTION_RULE (
    echo SPAWN_SELECTION_RULE requiere SPAWN_RANDOM_SEED.
    exit 1
)
if not defined SPAWN_RANDOM_SEED if defined SPAWN_RANDOM_SKIP (
    echo SPAWN_RANDOM_SKIP requiere SPAWN_RANDOM_SEED.
    exit 1
)
if defined SPAWN_RANDOM_SEED (
    if not exist "%ROUND_TEAMS_FILE%" (
        echo Falta %ROUND_TEAMS_FILE%; es obligatorio para spawn automatico.
        exit 1
    )
    if not defined SPAWN_SELECTION_RULE (
        echo Define SPAWN_SELECTION_RULE=0 o 1 para spawn automatico.
        exit 1
    )
    set "ROUND_OPTIONS=%ROUND_OPTIONS% --spawn-random-seed %SPAWN_RANDOM_SEED% --spawn-selection-rule %SPAWN_SELECTION_RULE%"
)
if defined SPAWN_RANDOM_SKIP set "ROUND_OPTIONS=%ROUND_OPTIONS% --spawn-random-skip %SPAWN_RANDOM_SKIP%"

set "SERVER_EXE=%~dp0target\release\overprime-local-server.exe"
if not defined OVERPRIME_SERVER_EXE if exist "%~dp0target\debug\overprime-local-server.exe" set "SERVER_EXE=%~dp0target\debug\overprime-local-server.exe"
if defined OVERPRIME_SERVER_EXE set "SERVER_EXE=%OVERPRIME_SERVER_EXE%"
if not exist "%SERVER_EXE%" (
    cargo build --release --offline
    if errorlevel 1 exit 1
)
if not exist "%SERVER_EXE%" (
    echo No se encuentra el ejecutable del servidor: %SERVER_EXE%
    exit 1
)

if not exist "..\captures\http" mkdir "..\captures\http"
if not exist "..\captures\game" mkdir "..\captures\game"
if not exist "..\captures\front" mkdir "..\captures\front"
if not exist "..\captures\game-udp" mkdir "..\captures\game-udp"
if not exist "responses" mkdir "responses"

%LAUNCH% "Overprime CDN local" /min "%SERVER_EXE%" --mode http --bind 127.0.0.1:18080 --root "%~dp0site" --capture-dir "%~dp0..\captures\http"
%LAUNCH% "Overprime login local" /min "%SERVER_EXE%" --mode overprime --bind 127.0.0.1:19000 --advertise 127.0.0.1:19001 --game-endpoint 127.0.0.1:7777 --response-dir "%~dp0responses" --capture-dir "%~dp0..\captures\game"
%LAUNCH% "Overprime frontal local" /min "%SERVER_EXE%" --mode overprime --bind 127.0.0.1:19001 --advertise 127.0.0.1:19001 --game-endpoint 127.0.0.1:7777 --response-dir "%~dp0responses-auto-join" --capture-dir "%~dp0..\captures\front" --tutorial-progress-file "%~dp0state\front-19001\tutorial.json" --hero-loadout-file "%~dp0state\front-19001\heroes.json" --match-directive-file "%~dp0state\front-19001\matches.json" %TUTORIAL_OPTION% %CUSTOM_STANDALONE_OPTION%
%LAUNCH% "Overprime partida UDP local" /min "%SERVER_EXE%" --mode unreal --bind 127.0.0.1:7777 --game-map "%GAME_MAP%" --hero-loadout-file "%~dp0state\front-19001\heroes.json" --match-directive-file "%~dp0state\front-19001\matches.json" %ROUND_OPTIONS% --capture-dir "%~dp0..\captures\game-udp"
%LAUNCH% "Overprime ping local" /min "%SERVER_EXE%" --mode ping --bind 127.0.0.1:27760

echo CDN: http://127.0.0.1:18080/
echo Login: 127.0.0.1:19000
echo Frontal: 127.0.0.1:19001
echo UDP de partida: 127.0.0.1:7777
echo Ping de region: 127.0.0.1:27760
echo Mapa para NMT_Welcome: %GAME_MAP%
echo Directivas de partida por GUID: %~dp0state\front-19001\matches.json
if defined OVERPRIME_PLAY_TUTORIAL echo Tutorial: progresion normal habilitada
if defined ROUND_OPTIONS echo Ronda y spawn: %ROUND_OPTIONS%
endlocal
