; af-mcp, which an agent may be running while the program that carries it is
; installed, updated or removed (#1621): included by both installers' hooks.
;
; Windows lets a running program be renamed, not written over: without this,
; an update with an agent open would stop at af-mcp.exe, or, silent, leave
; the old one. The agent goes on with the one it runs, and starts the new one
; the next time. The renamed ones are deleted by the next run that can.

!macro AF_FREE_AF_MCP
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
; in its own folder (`_?=`), where a user's own run is from a copy.
!macro AF_DISCONNECT_TOOLS
  ${If} $UpdateMode <> 1
  ${AndIf} $EXEDIR != $INSTDIR
    Push $0
    nsExec::Exec '"$INSTDIR\${MAINBINARYNAME}.exe" --disconnect'
    Pop $0
    Pop $0
  ${EndIf}
  ClearErrors
!macroend
