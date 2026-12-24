; af-mcp, which an agent may be running while the program that carries it is
; installed, updated or removed (#1621): included by both installers' hooks.
;
; Windows lets a running program be renamed, not written over: without this,
; an update with an agent open would stop at af-mcp.exe, or, silent, leave
; the old one. The agent goes on with the one it runs, and starts the new one
; the next time. The renamed ones are deleted by the next run that can.
;
; Both macros first make Tauri's own check that the program is not running,
; which the template makes only after the hooks: cancelled there, nothing may
; have been changed.

!macro AF_NOT_RUNNING
  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
!macroend

!macro AF_FREE_AF_MCP
  !insertmacro AF_NOT_RUNNING
  Push $0
  Delete "$INSTDIR\af-mcp.exe.old-*"
  ${If} ${FileExists} "$INSTDIR\af-mcp.exe"
    ClearErrors
    Delete "$INSTDIR\af-mcp.exe"
    ${If} ${Errors}
      StrCpy $0 1
      ${While} ${FileExists} "$INSTDIR\af-mcp.exe.old-$0"
        IntOp $0 $0 + 1
      ${EndWhile}
      Rename "$INSTDIR\af-mcp.exe" "$INSTDIR\af-mcp.exe.old-$0"
    ${EndIf}
  ${EndIf}
  ClearErrors
  Pop $0
!macroend

; Takes the program's af-mcp out of the AI tools that start it, as it goes:
; they would start a program that is not there. Not as an update or a
; reinstall removes the earlier version: the installer runs that uninstaller
; in its own folder (`_?=`), where a user's own run is from a copy. The same
; is so when the user chooses Uninstall in the installer, or cancels it once
; the earlier version is gone, which cannot be told apart here: the tools
; then keep naming af-mcp until it is installed again or taken out by hand.
!macro AF_DISCONNECT_TOOLS
  !insertmacro AF_NOT_RUNNING
  ${If} $UpdateMode <> 1
  ${AndIf} $EXEDIR != $INSTDIR
    Push $0
    nsExec::Exec '"$INSTDIR\${MAINBINARYNAME}.exe" --disconnect'
    Pop $0
    Pop $0
  ${EndIf}
  ClearErrors
!macroend

; After the uninstaller: an af-mcp an agent still runs cannot be deleted, but
; can be moved out of the folder, which then goes too. It is the system's
; temporary folder's to clear. Windows moves a running program only within
; its drive: installed on another than the temporary folder's, the file and
; its folder stay for the user to delete.
!macro AF_CLEAR_AF_MCP
  Push $0
  Push $1
  Push $2
  ${If} ${FileExists} "$INSTDIR\af-mcp.exe"
    GetTempFileName $2
    Delete $2
    Rename "$INSTDIR\af-mcp.exe" "$2"
  ${EndIf}
  FindFirst $0 $1 "$INSTDIR\af-mcp.exe.old-*"
  ${While} $1 != ""
    ClearErrors
    Delete "$INSTDIR\$1"
    ${If} ${Errors}
      GetTempFileName $2
      Delete $2
      Rename "$INSTDIR\$1" "$2"
    ${EndIf}
    FindNext $0 $1
  ${EndWhile}
  FindClose $0
  RMDir "$INSTDIR"
  ClearErrors
  Pop $2
  Pop $1
  Pop $0
!macroend
