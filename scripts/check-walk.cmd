@echo off
setlocal
rem Double-click beside the executable, from a bundle, or from the source checkout.
set "APP=%~dp0miyawaki.exe"
if not exist "%APP%" set "APP=%~dp0..\miyawaki.exe"
if not exist "%APP%" set "APP=%~dp0..\target\release\miyawaki.exe"
if not exist "%APP%" (
    echo Put this file next to miyawaki.exe and try again.
    pause
    exit /b 1
)
set "MIYAWAKI_CAPTURE="
set "MIYAWAKI_VIEW=walk:arrayanes"
set "MIYAWAKI_PROFILE=%TEMP%\miyawaki-walk-%RANDOM%-%RANDOM%.csv"
set "MIYAWAKI_GRAPHICS=laptop"
set "MIYAWAKI_TRAVERSE=quick"
set "MIYAWAKI_COMPACT=1"
set "MIYAWAKI_YAW="
set "MIYAWAKI_SYNC_GL=1"
echo The park will walk and turn automatically, then close.
echo Leave the keyboard and mouse alone and listen for the sound.
"%APP%"
set "RESULT=%ERRORLEVEL%"
if not "%RESULT%"=="0" echo The app exited with code %RESULT%.
if not exist "%MIYAWAKI_PROFILE%" (
    echo No result was saved. Let the walk run until it closes.
    pause
    exit /b 1
)
set "GLERROR="
set "COUNT=0"
set "PEAK0=-1"
set "PEAK1=-1"
rem park_ms, changed and first_gl_error. Compare the whole milliseconds.
for /f "usebackq skip=1 tokens=4,7,9 delims=," %%A in ("%MIYAWAKI_PROFILE%") do (
    set /a COUNT+=1 >nul
    set "GLERROR=%%C"
    for /f "tokens=1 delims=." %%D in ("%%A") do (
        setlocal EnableDelayedExpansion
        if %%D GTR !PEAK%%B! (endlocal & set "PEAK%%B=%%D") else endlocal
    )
)
if %PEAK0% EQU 0 echo All draws without scenery updates took under 1 ms.
if %PEAK0% GTR 0 echo Without a scenery update the slowest draw took about %PEAK0% ms.
if %PEAK1% EQU 0 echo All draws with scenery updates took under 1 ms.
if %PEAK1% GTR 0 echo With a scenery update the slowest draw took about %PEAK1% ms.
if %COUNT% LSS 100 (
    echo Incomplete walk. Saved %COUNT% of 100 measured frames.
    echo Partial results in "%MIYAWAKI_PROFILE%"
    pause
    exit /b 1
)
if not defined GLERROR echo This build records timings only.
if "%GLERROR%"=="0" echo No OpenGL error was reported during the walk.
if defined GLERROR if not "%GLERROR%"=="0" echo OpenGL reported error code %GLERROR%.
echo Results saved in "%MIYAWAKI_PROFILE%"
pause
