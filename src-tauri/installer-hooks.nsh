; ! Read by `build.rs` too: the application keeps its data in this folder of $APPDATA.
!define DATA_FOLDER "steam-account-switcher"

!define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define APPROVED_KEY "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"

Var MachineAutostart
Var DataIsLink
Var DeleteAttempt

; ! A silent installation shows no page, and only a page saves the language: without it, the
; uninstaller asks for one.
!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr "${MUI_LANGDLL_REGISTRY_ROOT}" "${MUI_LANGDLL_REGISTRY_KEY}" "${MUI_LANGDLL_REGISTRY_VALUENAME}" $LANGUAGE
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegValue HKCU "${APPROVED_KEY}" "${PRODUCTNAME}"

    ; ! Earlier versions run as administrator wrote the entry of the whole machine, without quotes and
    ; with a space at the end. It can only be removed with those rights, and only if it starts this copy.
    ReadRegStr $MachineAutostart HKLM "${RUN_KEY}" "${PRODUCTNAME}"
    ${If} $MachineAutostart == "$INSTDIR\${MAINBINARYNAME}.exe "
      DeleteRegValue HKLM "${RUN_KEY}" "${PRODUCTNAME}"
      DeleteRegValue HKLM "${APPROVED_KEY}" "${PRODUCTNAME}"
    ${EndIf}

    ${If} $DeleteAppDataCheckboxState = 1
      SetShellVarContext current
      ${If} $APPDATA != ""
        ; ! `/r` would empty the folder a link leads to.
        ${GetFileAttributes} "$APPDATA\${DATA_FOLDER}" "REPARSE_POINT" $DataIsLink
        ${If} $DataIsLink = 1
          RMDir "$APPDATA\${DATA_FOLDER}"
        ${Else}
          RMDir /r "$APPDATA\${DATA_FOLDER}"
        ${EndIf}
      ${EndIf}

      ; ! The browser of an application that has just been closed holds its files a little longer.
      ${If} $LOCALAPPDATA != ""
        ${For} $DeleteAttempt 1 40
          RMDir /r "$LOCALAPPDATA\${BUNDLEID}"
          ${IfNot} ${FileExists} "$LOCALAPPDATA\${BUNDLEID}\*.*"
            ${ExitFor}
          ${EndIf}
          Sleep 250
        ${Next}
      ${EndIf}
    ${EndIf}
  ${EndIf}
!macroend
