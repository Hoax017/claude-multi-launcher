; Installer hooks (bundle.windows.nsis.installerHooks in tauri.conf.json).
; They put the `claude-launcher` terminal command in the user PATH and take
; it out on uninstall. The PATH is edited by the command itself (see
; src/cli_path.rs): no NSIS plugin, no 1024-character string limit.

; An update must not fail because `claude-launcher.exe` is open in a
; terminal. The installer already closes the app itself, but not the
; terminal command: a running exe cannot be overwritten, but it can be
; renamed. The old copy is deleted now if it is free, or at the next reboot.
!macro NSIS_HOOK_PREINSTALL
  Delete "$INSTDIR\claude-launcher.exe.old"
  ${If} ${FileExists} "$INSTDIR\claude-launcher.exe"
    Rename "$INSTDIR\claude-launcher.exe" "$INSTDIR\claude-launcher.exe.old"
    Delete /REBOOTOK "$INSTDIR\claude-launcher.exe.old"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  nsExec::Exec '"$INSTDIR\claude-launcher.exe" path install'
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec '"$INSTDIR\claude-launcher.exe" path uninstall'
  Pop $0
  Delete /REBOOTOK "$INSTDIR\claude-launcher.exe.old"
!macroend
