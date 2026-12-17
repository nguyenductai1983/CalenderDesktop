@echo off
chcp 65001 >nul
setlocal enabledelayedexpansion
cd /d "%~dp0"

echo === Phat hanh phien ban moi (Lich Viet ^& Ghi chu) ===
for /f "delims=" %%t in ('git describe --tags --abbrev^=0 2^>nul') do set "LATEST_TAG=%%t"
if defined LATEST_TAG (
  echo Tag gan nhat: %LATEST_TAG%
) else (
  echo Tag gan nhat: chua co
)

set "INPUT_VER=%~1"
if "%INPUT_VER%"=="" (
  set /p "INPUT_VER=Nhap phien ban moi (vi du 0.2.1 hoac v0.2.1): "
)

set "VERSION=%INPUT_VER%"
if /i "%VERSION:~0,1%"=="v" set "VERSION=%VERSION:~1%"

if "%VERSION%"=="" (
  echo Loi: Chua nhap so phien ban.
  exit /b 1
)

set "TAG=v%VERSION%"
set "COMMIT_MSG=%~2"
if "%COMMIT_MSG%"=="" set "COMMIT_MSG=Release %TAG%"

git rev-parse "%TAG%" >nul 2>&1
if %errorlevel%==0 (
  echo Loi: Tag %TAG% da ton tai! Hay chon so phien ban lon hon.
  exit /b 1
)

powershell -NoProfile -Command ^
  "(Get-Content Cargo.toml) -replace 'version = \"[0-9]+\.[0-9]+\.[0-9]+\"', 'version = \"%VERSION%\"' | Set-Content Cargo.toml;" ^
  "(Get-Content apps/desktop/src-tauri/tauri.conf.json) -replace '\"version\": \"[0-9]+\.[0-9]+\.[0-9]+\"', '\"version\": \"%VERSION%\"' | Set-Content apps/desktop/src-tauri/tauri.conf.json"

where cargo >nul 2>&1
if %errorlevel%==0 cargo update -w --offline >nul 2>&1

echo.
echo -^> Dang phat hanh %TAG% (%COMMIT_MSG%)...
git add .
git diff --cached --quiet
if %errorlevel% neq 0 (
  git commit -m "%COMMIT_MSG%"
  if errorlevel 1 exit /b 1
) else (
  echo Khong co thay doi tep moi de commit, tiep tuc tao tag %TAG%...
)

git push
if errorlevel 1 exit /b 1

git tag "%TAG%"
if errorlevel 1 exit /b 1

git push origin "%TAG%"
if errorlevel 1 exit /b 1

echo.
echo Hoan tat phat hanh %TAG%!
echo Xem tien do build ^& tai ban cap nhat tai:
echo   https://github.com/nguyenductai1983/CalenderDesktop/actions
echo   https://github.com/nguyenductai1983/CalenderDesktop/releases
endlocal
