@echo off
setlocal
cd /d "%~dp0..\vodka-win64" || exit /b 1
set "LARP_SDL_PATH=%~dp0runtime"
set "PATH=%LARP_SDL_PATH%;%PATH%"
set "SDL_GAMECONTROLLERCONFIG=0300f04c6d0400004fc2000000000000,G29 Driving,leftx:a0,righttrigger:a1~,lefttrigger:a2~,platform:Windows,"
set "LARP_DS_SDL=1"
for %%F in ("mods\ViceHook.dll" "mods\G29Menu.asi" "%LARP_SDL_PATH%\SDL3.dll" "%LARP_SDL_PATH%\G29SdlRuntime_3_4_22.dll" "vodka-launcher.exe") do if not exist "%%~F" (
 echo Verifique a instalacao. Arquivo ausente: %%~F
 pause
 exit /b 1
)
if /i "%~1"=="check" exit /b 0
for %%P in (vodka.exe vodka-launcher.exe) do (
 tasklist /FI "IMAGENAME eq %%P" /NH | findstr /i /c:"%%P" >nul && (
  echo Feche o jogo e o launcher antes de continuar.
  pause
  exit /b 1
 )
)
start "" "vodka-launcher.exe"
