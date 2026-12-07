; Hooks for Tauri's NSIS installer (#824), named by
; `bundle.windows.nsis.installerHooks` in packages.conf.json.
;
; Tauri's file-association macros (FileAssociation.nsh) save the earlier
; default of `Software\Classes\.sacm` in a value named
; `SACM assurance case_backup` when installing, and put it back when
; uninstalling, but leave the value behind. They also write an empty default
; where there was no `.sacm` key, so the key stays. And installing over an
; installed copy saves our own class as the backup, which the uninstaller
; would then put back. These hooks undo exactly that and nothing more.
;
; The association's name must match `bundle.fileAssociations[].name` in
; tauri.conf.json; `cargo test -p af-desktop --test packaging` checks it.

!define AF_SACM_KEY "Software\Classes\.sacm"
!define AF_SACM_CLASS "SACM assurance case"
!define AF_SACM_BACKUP "SACM assurance case_backup"

Var AfSacmBackup
Var AfSacmBackupKept
Var AfSacmValue
Var AfSacmIndex
Var AfSacmEmpty

; Before APP_ASSOCIATE: when our class is already the default and a backup
; is there, the backup is the user's earlier default; keep it. A backup that
; names our own class (left by installing twice without these hooks) is
; never the user's, and is kept as "".
!macro NSIS_HOOK_PREINSTALL
  StrCpy $AfSacmBackupKept 0
  ClearErrors
  ReadRegStr $AfSacmValue SHCTX "${AF_SACM_KEY}" ""
  ${IfNot} ${Errors}
  ${AndIf} $AfSacmValue == "${AF_SACM_CLASS}"
    ClearErrors
    ReadRegStr $AfSacmBackup SHCTX "${AF_SACM_KEY}" "${AF_SACM_BACKUP}"
    ${IfNot} ${Errors}
      StrCpy $AfSacmBackupKept 1
      ${If} $AfSacmBackup == "${AF_SACM_CLASS}"
        StrCpy $AfSacmBackup ""
      ${EndIf}
    ${EndIf}
  ${EndIf}
!macroend

; After APP_ASSOCIATE, which has written our own class as the backup.
!macro NSIS_HOOK_POSTINSTALL
  ${If} $AfSacmBackupKept = 1
    WriteRegStr SHCTX "${AF_SACM_KEY}" "${AF_SACM_BACKUP}" "$AfSacmBackup"
  ${EndIf}
!macroend

; After APP_UNASSOCIATE has put the earlier default back from the backup.
!macro NSIS_HOOK_POSTUNINSTALL
  ClearErrors
  ReadRegStr $AfSacmValue SHCTX "${AF_SACM_KEY}" "${AF_SACM_BACKUP}"
  ${IfNot} ${Errors}
    DeleteRegValue SHCTX "${AF_SACM_KEY}" "${AF_SACM_BACKUP}"
  ${EndIf}

  ; Remove the key only when nothing is left in it but an empty default:
  ; no subkey, no named value, and no default other than "".
  StrCpy $AfSacmEmpty 1
  ClearErrors
  EnumRegKey $AfSacmValue SHCTX "${AF_SACM_KEY}" 0
  ${If} ${Errors}
    ; No `.sacm` key at all.
    StrCpy $AfSacmEmpty 0
  ${ElseIf} $AfSacmValue != ""
    StrCpy $AfSacmEmpty 0
  ${EndIf}
  ${If} $AfSacmEmpty = 1
    ClearErrors
    ReadRegStr $AfSacmValue SHCTX "${AF_SACM_KEY}" ""
    ${IfNot} ${Errors}
    ${AndIf} $AfSacmValue != ""
      StrCpy $AfSacmEmpty 0
    ${EndIf}
  ${EndIf}
  ; EnumRegValue sets the error flag past the last value; the default
  ; value's name is "", every other value's is not.
  StrCpy $AfSacmIndex 0
  ${DoWhile} $AfSacmEmpty = 1
    ClearErrors
    EnumRegValue $AfSacmValue SHCTX "${AF_SACM_KEY}" $AfSacmIndex
    ${If} ${Errors}
      ${Break}
    ${EndIf}
    ${If} $AfSacmValue != ""
      StrCpy $AfSacmEmpty 0
    ${EndIf}
    IntOp $AfSacmIndex $AfSacmIndex + 1
  ${Loop}
  ${If} $AfSacmEmpty = 1
    DeleteRegValue SHCTX "${AF_SACM_KEY}" ""
    DeleteRegKey /ifempty SHCTX "${AF_SACM_KEY}"
  ${EndIf}
!macroend
