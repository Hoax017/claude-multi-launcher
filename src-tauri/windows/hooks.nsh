; Installer hooks (bundle.windows.nsis.installerHooks in tauri.conf.json).
; They put the `claude-launcher` terminal command in the user PATH and take
; it out on uninstall. The PATH is edited by the command itself (see
; src/cli_path.rs): no NSIS plugin, no 1024-character string limit.

!macro NSIS_HOOK_POSTINSTALL
  nsExec::Exec '"$INSTDIR\claude-launcher.exe" path install'
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec '"$INSTDIR\claude-launcher.exe" path uninstall'
  Pop $0
!macroend
