@echo off
REM ========================================
REM AiLingual - Clean Build Script
REM ========================================
REM This script performs a clean rebuild of the entire application

cd /d "%~dp0"

echo.
echo ========================================
echo    AiLingual - Clean Build
echo ========================================
echo.

REM Step 1: Kill any running instances
echo [1/4] Stopping any running instances...
taskkill /F /IM ailingual.exe 2>NUL
timeout /t 1 /nobreak >nul

REM Step 2: Clean Rust build artifacts
echo [2/4] Cleaning Rust build artifacts...
if exist "target" (
    echo Removing target directory...
    rd /S /Q "target"
)

REM Step 3: Clean Cargo cache for this project
echo [3/4] Cleaning Cargo cache...
cargo clean

REM Step 4: Rebuild in release mode
echo [4/4] Building AiLingual in release mode...
cargo build --release

if %ERRORLEVEL% NEQ 0 (
    echo.
    echo ========================================
    echo Build FAILED!
    echo ========================================
    pause
    exit /b 1
)

echo.
echo ========================================
echo Build Successful!
echo ========================================
echo.
echo Executable location: target\release\ailingual.exe
echo.

REM Check executable size
if exist "target\release\ailingual.exe" (
    for %%A in ("target\release\ailingual.exe") do echo Executable size: %%~zA bytes
)

echo.
echo You can now run: start_ailingual.bat
echo.
pause
