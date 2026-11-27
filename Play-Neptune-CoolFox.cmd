@echo off
setlocal
cd /d "%~dp0"
set "NEPTUNE_DATA=%~dp0user-data"
set "VICTORY_CACHE_DIR=%NEPTUNE_DATA%\cache"
set "VICTORY_DATA_DIR=%NEPTUNE_DATA%\saves"
set "TEMP=%NEPTUNE_DATA%\temp"
set "TMP=%TEMP%"
set "VICTORY_DISCORD=0"
if not defined VICTORY_DISPLAY_MODE set "VICTORY_DISPLAY_MODE=1920x1080"
if not defined VICTORY_RELAY_COPY_RUNS set "VICTORY_RELAY_COPY_RUNS=1"
set "GAME=%VICTORY_GAME_EXE%"
if not defined GAME (echo Set VICTORY_GAME_EXE to your game executable first. & exit /b 1)
for %%D in ("%NEPTUNE_DATA%\logs" "%TEMP%" "%VICTORY_CACHE_DIR%" "%VICTORY_DATA_DIR%") do if not exist "%%~D" mkdir "%%~D" || exit /b 1
set "PROFILE="
if /i "%~1"=="--ram16" (
  set "PROFILE=-Ram16"
  shift
) else if /i "%~1"=="--anyxboxx" (
  set "PROFILE=-AnyXboxX"
  shift
)
if not "%~2"=="" exit /b 2
if not "%~1"=="" if /i not "%~1"=="--check" exit /b 2
set "MODE=-Warm"
set "LOG=%NEPTUNE_DATA%\logs\play.log"
if /i "%~1"=="--check" (
  set "MODE=-CheckOnly"
  set "LOG=%NEPTUNE_DATA%\logs\check.log"
)
echo Neptune + Cool Fox is starting. The first play session prepares the shader cache.
echo Log: "%LOG%"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0runtime\play.ps1" -Game "%GAME%" -FrametimeDump -NoAutoA %PROFILE% %MODE% >"%LOG%" 2>&1
set "RESULT=%ERRORLEVEL%"
if not "%RESULT%"=="0" (
  echo Neptune exited with code %RESULT%. See "%LOG%".
  if /i not "%~1"=="--check" pause
)
exit /b %RESULT%
