@echo off
chcp 65001 >nul
cd /d "%~dp0"
echo [Graphify Studio] 로컬 지식그래프 구축 GUI 스튜디오를 시작합니다...
echo (창을 닫거나 Ctrl+C를 누르면 로컬 스튜디오 서버가 종료됩니다)
gamebook-graphify gui --dir "."
