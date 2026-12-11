@echo off
setlocal EnableDelayedExpansion
cd /d "%~dp0"
title SQLite Viewer

REM ---------------------------------------------------------------
REM  SQLite Viewer launcher
REM  - If sqlite-viewer.exe already exists, just run it.
REM  - Otherwise builds the frontend + Rust binary first.
REM  - Opens http://127.0.0.1:3000 in your browser.
REM  - Close this window (or press Ctrl+C) to stop the server.
REM ---------------------------------------------------------------

set "PORT_TO_CHECK=3000"

REM --- Already running on port 3000? Just open the browser. ---
netstat -ano | findstr /R /C:":%PORT_TO_CHECK% .*LISTENING" >nul 2>&1
if not errorlevel 1 (
    echo SQLite Viewer appears to already be running on port %PORT_TO_CHECK%.
    echo Opening http://127.0.0.1:%PORT_TO_CHECK% in your browser...
    start "" http://127.0.0.1:%PORT_TO_CHECK%
    exit /b 0
)

REM --- Build if the executable is missing ---
if not exist "sqlite-viewer.exe" (
    echo sqlite-viewer.exe not found - building it now ^(first run only^)...
    echo.

    where npm >nul 2>&1
    if errorlevel 1 (
        echo [ERROR] npm/Node.js not found. Install Node.js from https://nodejs.org then run this again.
        pause
        exit /b 1
    )

    echo [1/3] Building frontend...
    pushd frontend
    if not exist "node_modules" call npm install
    call npm run build
    if errorlevel 1 (
        echo [ERROR] Frontend build failed.
        popd
        pause
        exit /b 1
    )
    popd

    echo [2/3] Building Rust binary...
    set "VCVARS="
    if exist "C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvarsall.bat" set "VCVARS=C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Auxiliary\Build\vcvarsall.bat"
    if exist "C:\Program Files\Microsoft Visual Studio\2022\Professional\VC\Auxiliary\Build\vcvarsall.bat" set "VCVARS=C:\Program Files\Microsoft Visual Studio\2022\Professional\VC\Auxiliary\Build\vcvarsall.bat"
    if exist "C:\Program Files\Microsoft Visual Studio\2022\Enterprise\VC\Auxiliary\Build\vcvarsall.bat" set "VCVARS=C:\Program Files\Microsoft Visual Studio\2022\Enterprise\VC\Auxiliary\Build\vcvarsall.bat"
    if exist "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat" set "VCVARS=C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat"

    if defined VCVARS (
        call "!VCVARS!" x64 >nul 2>&1
    )
    cargo build --release
    if errorlevel 1 (
        echo [ERROR] Rust build failed. On Windows you need Visual Studio 2022 with
        echo         "Desktop development with C++" ^(provides link.exe^), then run again.
        pause
        exit /b 1
    )

    echo [3/3] Copying binary...
    copy /y "target\release\sqlite-viewer.exe" "sqlite-viewer.exe" >nul
    echo Build complete.
    echo.
)

REM --- Run server and open browser ---
echo Starting SQLite Viewer at http://127.0.0.1:%PORT_TO_CHECK%
echo Press Ctrl+C or close this window to stop the server.
echo.
start "" /b cmd /c "ping -n 3 127.0.0.1 >nul & start http://127.0.0.1:%PORT_TO_CHECK%"

sqlite-viewer.exe

echo.
echo Server stopped.
pause
