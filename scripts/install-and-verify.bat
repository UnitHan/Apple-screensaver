@echo off
chcp 65001 >nul 2>&1
title AppleScreensaver 설치 및 검증

:: ─── 관리자 권한 확인 ───
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo [오류] 관리자 권한으로 실행해주세요.
    echo        우클릭 → "관리자 권한으로 실행"
    pause
    exit /b 1
)

echo ============================================
echo   AppleScreensaver 설치 및 검증 스크립트
echo ============================================
echo.

:: ─── 1. exe 찾기 ───
set "EXE_PATH=%~dp0..\src-tauri\target\release\apple-screensaver.exe"
if not exist "%EXE_PATH%" (
    echo [오류] apple-screensaver.exe를 찾을 수 없습니다.
    echo        경로: %EXE_PATH%
    echo        먼저 npm run build 를 실행하세요.
    pause
    exit /b 1
)
echo [1/5] exe 파일 확인 ............ OK
echo        %EXE_PATH%

:: ─── 2. exe → scr 복사 (System32) ───
set "SCR_NAME=AppleScreensaver.scr"
set "SCR_DEST=%SystemRoot%\System32\%SCR_NAME%"

copy /y "%EXE_PATH%" "%SCR_DEST%" >nul 2>&1
if %errorlevel% neq 0 (
    echo [오류] System32에 복사 실패. 관리자 권한을 확인하세요.
    pause
    exit /b 1
)
echo [2/5] scr 복사 완료 ............ OK
echo        %SCR_DEST%

:: ─── 3. 레지스트리 설정 ───
reg add "HKCU\Control Panel\Desktop" /v SCRNSAVE.EXE /t REG_SZ /d "%SCR_DEST%" /f >nul 2>&1
reg add "HKCU\Control Panel\Desktop" /v ScreenSaveActive /t REG_SZ /d 1 /f >nul 2>&1
reg add "HKCU\Control Panel\Desktop" /v ScreenSaveTimeOut /t REG_SZ /d 300 /f >nul 2>&1
echo [3/5] 레지스트리 설정 .......... OK

:: ─── 4. 검증 ───
echo.
echo ============================================
echo   설치 검증 결과
echo ============================================
echo.

set "PASS=0"
set "FAIL=0"

:: 4-1. scr 파일 존재 확인
if exist "%SCR_DEST%" (
    echo [PASS] scr 파일 존재: %SCR_DEST%
    set /a PASS+=1
) else (
    echo [FAIL] scr 파일 없음: %SCR_DEST%
    set /a FAIL+=1
)

:: 4-2. 파일 크기 확인 (0바이트가 아닌지)
for %%A in ("%SCR_DEST%") do set "FILE_SIZE=%%~zA"
if %FILE_SIZE% GTR 0 (
    set /a FILE_SIZE_MB=%FILE_SIZE% / 1048576
    echo [PASS] 파일 크기: %FILE_SIZE% bytes
    set /a PASS+=1
) else (
    echo [FAIL] 파일 크기가 0입니다
    set /a FAIL+=1
)

:: 4-3. SCRNSAVE.EXE 레지스트리 확인
set "REG_SCR="
for /f "tokens=3*" %%a in ('reg query "HKCU\Control Panel\Desktop" /v SCRNSAVE.EXE 2^>nul ^| findstr /i "SCRNSAVE.EXE"') do set "REG_SCR=%%a"
if /i "%REG_SCR%"=="%SCR_DEST%" (
    echo [PASS] SCRNSAVE.EXE = %REG_SCR%
    set /a PASS+=1
) else (
    echo [FAIL] SCRNSAVE.EXE = %REG_SCR% (기대값: %SCR_DEST%^)
    set /a FAIL+=1
)

:: 4-4. ScreenSaveActive 확인
set "REG_ACTIVE="
for /f "tokens=3" %%a in ('reg query "HKCU\Control Panel\Desktop" /v ScreenSaveActive 2^>nul ^| findstr /i "ScreenSaveActive"') do set "REG_ACTIVE=%%a"
if "%REG_ACTIVE%"=="1" (
    echo [PASS] ScreenSaveActive = 1
    set /a PASS+=1
) else (
    echo [FAIL] ScreenSaveActive = %REG_ACTIVE% (기대값: 1^)
    set /a FAIL+=1
)

:: 4-5. ScreenSaveTimeOut 확인
set "REG_TIMEOUT="
for /f "tokens=3" %%a in ('reg query "HKCU\Control Panel\Desktop" /v ScreenSaveTimeOut 2^>nul ^| findstr /i "ScreenSaveTimeOut"') do set "REG_TIMEOUT=%%a"
if "%REG_TIMEOUT%"=="300" (
    echo [PASS] ScreenSaveTimeOut = 300 (5분^)
    set /a PASS+=1
) else (
    echo [FAIL] ScreenSaveTimeOut = %REG_TIMEOUT% (기대값: 300^)
    set /a FAIL+=1
)

:: ─── 5. 결과 요약 ───
echo.
echo ============================================
set /a TOTAL=%PASS%+%FAIL%
echo   검증 결과: %PASS%/%TOTAL% 통과
if %FAIL% EQU 0 (
    echo   상태: 모든 검증 통과
    echo.
    echo   화면 보호기가 정상 설치되었습니다.
    echo   설정 → 개인 설정 → 잠금 화면 → 화면 보호기
    echo   에서 "AppleScreensaver"를 확인하세요.
) else (
    echo   상태: %FAIL%개 항목 실패
)
echo ============================================
echo.
pause
