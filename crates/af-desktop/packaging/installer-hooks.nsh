; Hooks for Tauri's NSIS installer (#824), named by
; `bundle.windows.nsis.installerHooks` in packages.conf.json.
;
; Tauri's file-association macros (FileAssociation.nsh) save the earlier
; default of `Software\Classes\.sacm` in a value named
; `SACM assurance case_backup` when installing, and write it back as the
; default when uninstalling, but:
;   - leave the backup value behind;
;   - write an empty default where there was none, and so leave the key;
;   - save our own class as the backup when installing over an installed
;     copy, which the uninstaller then puts back;
;   - write the backup over whatever the default is at uninstall, even
;     when another program has taken `.sacm` since.
; The hooks on `.sacm` undo exactly that and nothing more. Only a string (REG_SZ)
; default is kept as it is; a default of another type is not handled.
;
; The association's name must match `bundle.fileAssociations[].name` in
; tauri.conf.json; `cargo test -p af-desktop --test packaging` checks it.

; af-mcp in use, and the AI tools that start it (#1621): af-mcp.nsh.
!include "${__FILEDIR__}\af-mcp.nsh"

!define AF_SACM_KEY "Software\Classes\.sacm"
!define AF_SACM_CLASS "SACM assurance case"
!define AF_SACM_BACKUP "SACM assurance case_backup"

Var AfSacmValue
Var AfSacmBackup
Var AfSacmBackupKept
Var AfSacmOther
Var AfSacmHadDefault
Var AfSacmDefault

; Before APP_ASSOCIATE. When our class is already the default, an earlier
; install has saved the user's default as the backup: keep it. A backup that
; is missing or names our own class is never the user's, and becomes "".
!macro NSIS_HOOK_PREINSTALL
  !insertmacro AF_FREE_AF_MCP
  StrCpy $AfSacmBackupKept 0
  ClearErrors
  ReadRegStr $AfSacmValue SHCTX "${AF_SACM_KEY}" ""
  ${IfNot} ${Errors}
  ${AndIf} $AfSacmValue == "${AF_SACM_CLASS}"
    StrCpy $AfSacmBackupKept 1
    ClearErrors
    ReadRegStr $AfSacmBackup SHCTX "${AF_SACM_KEY}" "${AF_SACM_BACKUP}"
    ${If} ${Errors}
    ${OrIf} $AfSacmBackup == "${AF_SACM_CLASS}"
      StrCpy $AfSacmBackup ""
    ${EndIf}
  ${EndIf}
  ClearErrors
!macroend

; After APP_ASSOCIATE, which has written our own class as the backup.
!macro NSIS_HOOK_POSTINSTALL
  ${If} $AfSacmBackupKept = 1
    WriteRegStr SHCTX "${AF_SACM_KEY}" "${AF_SACM_BACKUP}" "$AfSacmBackup"
  ${EndIf}
!macroend

; Before APP_UNASSOCIATE: what `.sacm` holds now. When its default is no
; longer our class, the user or another program has set it since, and the
; uninstaller must leave it as it is.
!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro AF_DISCONNECT_TOOLS
  StrCpy $AfSacmOther 0
  StrCpy $AfSacmHadDefault 0
  ClearErrors
  ReadRegStr $AfSacmDefault SHCTX "${AF_SACM_KEY}" ""
  ${IfNot} ${Errors}
    StrCpy $AfSacmHadDefault 1
  ${EndIf}
  ${If} $AfSacmHadDefault = 0
  ${OrIf} $AfSacmDefault != "${AF_SACM_CLASS}"
    StrCpy $AfSacmOther 1
  ${EndIf}
  ClearErrors
!macroend

; After APP_UNASSOCIATE, which has written the backup as the default.
!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$INSTDIR\af-mcp.exe.old-*"
  RMDir "$INSTDIR"
  ClearErrors
  DeleteRegValue SHCTX "${AF_SACM_KEY}" "${AF_SACM_BACKUP}"
  ${If} $AfSacmOther = 1
    ; Put back the default the uninstaller found, or its absence.
    ${If} $AfSacmHadDefault = 1
      WriteRegStr SHCTX "${AF_SACM_KEY}" "" "$AfSacmDefault"
    ${Else}
      DeleteRegValue SHCTX "${AF_SACM_KEY}" ""
    ${EndIf}
  ${Else}
    ; The default is the backup: "" when `.sacm` had no default before.
    ClearErrors
    ReadRegStr $AfSacmValue SHCTX "${AF_SACM_KEY}" ""
    ${IfNot} ${Errors}
    ${AndIf} $AfSacmValue == ""
      DeleteRegValue SHCTX "${AF_SACM_KEY}" ""
    ${EndIf}
  ${EndIf}
  ; The key goes only when no value and no subkey is left in it (NSIS:
  ; /ifempty), in every case: never one that still holds anything.
  DeleteRegKey /ifempty SHCTX "${AF_SACM_KEY}"
  ClearErrors
!macroend
