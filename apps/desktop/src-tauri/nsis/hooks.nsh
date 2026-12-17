!macro NSIS_HOOK_PREINSTALL
  ; Tự động đóng chương trình đang chạy ngầm ở System Tray / Desktop Widget trước khi ghi đè tệp mới
  nsExec::ExecToLog 'taskkill /F /IM calender-desktop.exe /T'
  Sleep 500
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; Tự động đóng chương trình đang chạy ngầm trước khi gỡ cài đặt
  nsExec::ExecToLog 'taskkill /F /IM calender-desktop.exe /T'
  Sleep 500
!macroend
