; 설치 전: 실행 중인 프로세스 강제 종료
!macro NSIS_HOOK_PREINSTALL
  nsExec::ExecToLog 'taskkill /f /im apple-screensaver.exe'
  Sleep 1500
!macroend

; 제거 전: 실행 중인 프로세스 강제 종료
!macro NSIS_HOOK_PREUNINSTALL
  nsExec::ExecToLog 'taskkill /f /im apple-screensaver.exe'
  Sleep 1500
!macroend
