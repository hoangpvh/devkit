; The installer notes its language on its last page, which a silent install does not show.
; Without the note, uninstalling starts by asking for a language.
!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr "${MUI_LANGDLL_REGISTRY_ROOT}" "${MUI_LANGDLL_REGISTRY_KEY}" "${MUI_LANGDLL_REGISTRY_VALUENAME}" $LANGUAGE
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ${GetOptions} $CMDLINE "/ERASEDATA" $R0
  ${IfNot} ${Errors}
    StrCpy $DeleteAppDataCheckboxState 1
  ${EndIf}
!macroend

; The web view keeps its files open for a moment after DevKit has quit.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    StrCpy $R0 0
    ${While} $R0 < 20
      ${IfNot} ${FileExists} "$LOCALAPPDATA\${BUNDLEID}\*.*"
      ${AndIfNot} ${FileExists} "$APPDATA\${BUNDLEID}\*.*"
        ${Break}
      ${EndIf}
      Sleep 500
      RMDir /r "$LOCALAPPDATA\${BUNDLEID}"
      RMDir /r "$APPDATA\${BUNDLEID}"
      IntOp $R0 $R0 + 1
    ${EndWhile}
  ${EndIf}
!macroend
