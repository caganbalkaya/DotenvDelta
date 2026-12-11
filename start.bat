@echo off
setlocal
cd /d "%~dp0"
set "DELTABIN=%~dp0dotenvdelta.exe"
if not exist "%DELTABIN%" set "DELTABIN=%~dp0target\release\dotenvdelta.exe"
if not exist "%DELTABIN%" (
  echo Build first: cargo build --release --locked --offline
  pause
  exit /b 2
)
echo DotenvDelta demo - synthetic files only
echo.
echo [1/2] Incomplete configuration: expected findings
"%DELTABIN%" --example examples\template.env --env examples\incomplete.env
echo.
echo [2/2] Ready configuration: expected PASS
"%DELTABIN%" --example examples\template.env --env examples\ready.env
echo.
echo For your project: dotenvdelta.exe --example PATH --env PATH
pause
