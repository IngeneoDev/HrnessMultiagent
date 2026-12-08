@echo off
setlocal
cd /d "%~dp0"
py desktop_app.py
if errorlevel 1 python desktop_app.py
