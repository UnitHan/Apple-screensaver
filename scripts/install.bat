@echo off
:: AppleScreensaver 자동 설치 스크립트
:: 관리자 권한 필요

:: 관리자 권한 확인
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo 관리자 권한으로 실행해주세요.
    echo 이 파일을 우클릭 → "관리자 권한으로 실행" 하세요.
    pause
    exit /b 1
)

:: scr 파일을 System32에 복사
copy /y "%~dp0AppleScreensaver.scr" "%SystemRoot%\System32\AppleScreensaver.scr"

if %errorlevel% equ 0 (
    :: 레지스트리에 화면보호기 설정
    reg add "HKCU\Control Panel\Desktop" /v SCRNSAVE.EXE /t REG_SZ /d "%SystemRoot%\System32\AppleScreensaver.scr" /f
    reg add "HKCU\Control Panel\Desktop" /v ScreenSaveActive /t REG_SZ /d 1 /f
    reg add "HKCU\Control Panel\Desktop" /v ScreenSaveTimeOut /t REG_SZ /d 300 /f
    echo.
    echo ✅ AppleScreensaver 설치 완료!
    echo    대기 시간: 5분 (300초)
    echo.
) else (
    echo ❌ 설치 실패. 관리자 권한을 확인하세요.
)

pause
