@echo off
setlocal
cd /d "%~dp0.."
where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust/Cargo nao encontrado. Instale em https://rustup.rs/
  pause
  exit /b 1
)
cargo build --release
if errorlevel 1 (
  echo Falha na compilacao.
  pause
  exit /b 1
)
if not exist "dist" mkdir dist
copy /Y "target\release\nexus-browser.exe" "dist\NexusBrowser.exe"
if exist "browser" xcopy "browser" "dist\browser\" /E /I /Y
if exist "data" xcopy "data" "dist\data\" /E /I /Y
echo.
echo Build concluido em dist\NexusBrowser.exe
pause
