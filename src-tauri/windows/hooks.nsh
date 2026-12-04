; Installer hooks (bundle.windows.nsis.installerHooks in tauri.conf.json).
; They put the `claude-launcher` terminal command in the user PATH and take
; it out on uninstall. The PATH is edited by the command itself (see
; src/cli_path.rs): no NSIS plugin, no 1024-character string limit.

; Up to 0.3.1 the installer offered "all users" (Program Files, HKLM) or
; "only me". It now installs per user only, without admin rights, so it
; cannot replace a copy in Program Files. This removes such a copy with its
; own uninstaller, run as admin (one UAC prompt), in place (`_?=`) so the
; wait covers the whole uninstall, then deletes the uninstaller and the
; folder. Profiles and settings are kept (no /DELETEAPPDATA).
; Uses $R9 for the install folder of the old copy.
!macro LEGACY_UNINSTALL_AS_ADMIN
  ${If} ${FileExists} "$R9\uninstall.exe"
    ExecShellWait "runas" "$SYSDIR\cmd.exe" '/c ""$R9\uninstall.exe" /S _?=$R9 && del /f /q "$R9\uninstall.exe" && rmdir "$R9""' SW_HIDE
    ${If} ${FileExists} "$R9\${MAINBINARYNAME}.exe"
      MessageBox MB_ICONEXCLAMATION|MB_OK "The previous version of ${PRODUCTNAME} in $R9 could not be removed.$\r$\n$\r$\nThe new version is installed for your account. You can remove the old one later from Settings > Apps."
    ${EndIf}
  ${EndIf}
!macroend

; Removes the quotes around a registry path value in $R9.
!macro LEGACY_UNQUOTE_R9
  StrCpy $R8 $R9 1
  ${If} $R8 == '"'
    StrCpy $R9 $R9 "" 1
    StrCpy $R9 $R9 -1
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  Push $R8
  Push $R9

  ; Old "all users" install, registered in HKLM.
  ReadRegStr $R9 HKLM "${MANUPRODUCTKEY}" ""
  ${If} $R9 == ""
    ReadRegStr $R9 HKLM "${UNINSTKEY}" "InstallLocation"
    !insertmacro LEGACY_UNQUOTE_R9
  ${EndIf}
  ${If} $R9 != ""
    !insertmacro LEGACY_UNINSTALL_AS_ADMIN
  ${EndIf}

  ; Old install registered for this user but with its files in a folder the
  ; installer cannot write to (Program Files): the previous location restored
  ; in $INSTDIR. Remove that copy, then install in the per-user folder.
  ClearErrors
  FileOpen $R8 "$INSTDIR\.write-test" w
  ${If} ${Errors}
    StrCpy $R9 $INSTDIR
    !insertmacro LEGACY_UNINSTALL_AS_ADMIN
    StrCpy $INSTDIR "$LOCALAPPDATA\${PRODUCTNAME}"
    CreateDirectory $INSTDIR
    SetOutPath $INSTDIR
  ${Else}
    FileClose $R8
    Delete "$INSTDIR\.write-test"
  ${EndIf}

  Pop $R9
  Pop $R8

  ; An update must not fail because `claude-launcher.exe` is open in a
  ; terminal. The installer already closes the app itself, but not the
  ; terminal command: a running exe cannot be overwritten, but it can be
  ; renamed. The old copy is deleted now if it is free, or at the next reboot.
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
