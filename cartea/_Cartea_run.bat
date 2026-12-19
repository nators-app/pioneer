@echo off
chcp 65001 >nul
setlocal
cd /d "%~dp0"
where cartea >nul 2>nul
if %ERRORLEVEL% EQU 0 (
  cartea gui --dir .
  goto :eof
)
if exist "%~dp0engine_rust\Cargo.toml" (
  cargo run --release --manifest-path "%~dp0engine_rust\Cargo.toml" -- gui --dir .
  goto :eof
)
start "" "%~dp0index.latest.html"
