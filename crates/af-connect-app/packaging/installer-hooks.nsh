; Hooks for Tauri's NSIS installer of Assurance Forge Connect, named by
; `bundle.windows.nsis.installerHooks` in packages.conf.json.

!include "${__FILEDIR__}\..\..\af-desktop\packaging\af-mcp.nsh"

!macro NSIS_HOOK_PREINSTALL
  !insertmacro AF_FREE_AF_MCP
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro AF_DISCONNECT_TOOLS
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$INSTDIR\af-mcp.exe.old-*"
  RMDir "$INSTDIR"
  ClearErrors
!macroend
