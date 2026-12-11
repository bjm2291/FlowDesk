@echo off
setlocal
chcp 65001 >nul
set "FLOWDESK_DATA_DIR=%~dp0pb_data"
if not "%~1"=="" set "FLOWDESK_DATA_DIR=%~f1"
cd /d "%~dp0"
if not exist "pocketbase.exe" (
  echo [提示] 未检测到 pocketbase.exe
  echo 请先从 https://github.com/pocketbase/pocketbase/releases 下载并解压到此目录。
  pause
  exit /b 1
)
start "" "http://127.0.0.1:8090"
pocketbase.exe serve --http=127.0.0.1:8090 --dir="%FLOWDESK_DATA_DIR%" --publicDir="%~dp0pb_public" --migrationsDir="%~dp0pb_migrations" --hooksDir="%~dp0pb_hooks"
