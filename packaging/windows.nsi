Unicode true
RequestExecutionLevel user
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

Name "Punterola"
OutFile "Punterola-${APP_VERSION}-windows-x64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Punterola"
SetCompressor /SOLID lzma
VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName" "Punterola"
VIAddVersionKey "FileDescription" "Punterola Setup"
VIAddVersionKey "FileVersion" "${APP_VERSION}"
VIAddVersionKey "LegalCopyright" "Punterola contributors"
!define MUI_ICON "punterola.ico"
!define MUI_UNICON "punterola.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\punterola-app.exe"
!define MUI_FINISHPAGE_RUN_TEXT "$(RunPunterola)"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Punterola"

!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"

LangString RunPunterola ${LANG_ENGLISH} "Run Punterola"
LangString RunPunterola ${LANG_SPANISH} "Ejecutar Punterola"
LangString UnsafePath ${LANG_ENGLISH} "Choose a regular installation directory outside the Punterola and Curseta data folders."
LangString UnsafePath ${LANG_SPANISH} "Elige una carpeta de instalación normal, fuera de las carpetas de datos de Punterola y Curseta."
LangString DestinationInUse ${LANG_ENGLISH} "The destination already contains files in use by Punterola. Uninstall the existing copy or choose another folder."
LangString DestinationInUse ${LANG_SPANISH} "El destino ya contiene archivos que usa Punterola. Desinstala la copia existente o elige otra carpeta."
LangString AppRunning ${LANG_ENGLISH} "Punterola could not close. Close it and run this again."
LangString AppRunning ${LANG_SPANISH} "No se pudo cerrar Punterola. Cierra la aplicación y vuelve a intentarlo."
LangString InstallFailed ${LANG_ENGLISH} "Punterola could not finish installing."
LangString InstallFailed ${LANG_SPANISH} "No se pudo terminar de instalar Punterola."
LangString RemoveFailed ${LANG_ENGLISH} "Some program files could not be removed. Close Punterola and try again."
LangString RemoveFailed ${LANG_SPANISH} "No se pudieron eliminar algunos archivos del programa. Cierra Punterola y vuelve a intentarlo."

!macro StopWith MESSAGE CODE
    MessageBox MB_OK|MB_ICONSTOP "$(${MESSAGE})" /SD IDOK
    SetErrorLevel ${CODE}
    Abort
!macroend

!macro RejectReparse PATH
    System::Call 'kernel32::GetFileAttributesW(w "${PATH}") i .r0'
    ${If} $0 != -1
        IntOp $0 $0 & 0x400
        ${If} $0 != 0
            Goto unsafe_path
        ${EndIf}
    ${EndIf}
!macroend

!macro RejectDataTree ROOT NAME
    StrCpy $1 "${ROOT}\${NAME}\"
    StrLen $2 $1
    StrCpy $3 "$INSTDIR\" $2
    StrCmp $1 $3 unsafe_path
!macroend

!macro ValidateDir PREFIX
Function ${PREFIX}ValidateDir
    System::Call 'kernel32::GetFullPathNameW(w "$INSTDIR", i ${NSIS_MAX_STRLEN}, w .r4, p 0) i .r0'
    ${If} $0 == 0
    ${OrIf} $0 >= ${NSIS_MAX_STRLEN}
        Goto unsafe_path
    ${EndIf}
    StrCpy $INSTDIR $4
    !insertmacro RejectDataTree "$LOCALAPPDATA" "Punterola"
    !insertmacro RejectDataTree "$LOCALAPPDATA" "Curseta"
    ReadEnvStr $0 "LOCALAPPDATA"
    ${If} $0 != ""
        !insertmacro RejectDataTree "$0" "Punterola"
        !insertmacro RejectDataTree "$0" "Curseta"
    ${EndIf}
    StrCpy $4 "$INSTDIR"
    check_parent:
        !insertmacro RejectReparse "$4"
        ${GetParent} "$4" $4
        StrCmp $4 "" 0 check_parent
    !include "check-dirs.nsh"
    Return
    unsafe_path:
        !insertmacro StopWith UnsafePath 3
FunctionEnd
!macroend
!insertmacro ValidateDir ""
!insertmacro ValidateDir "un."

!macro CloseApp
    ; Scope the close request to the GUI installed in this directory.
    System::Call 'kernel32::SetEnvironmentVariableW(w "PUNTEROLA_SETUP_DIR", w "$INSTDIR") i .r0'
    StrCpy $1 "$WINDIR\Sysnative\WindowsPowerShell\v1.0\powershell.exe"
    IfFileExists "$1" +2
    StrCpy $1 "$SYSDIR\WindowsPowerShell\v1.0\powershell.exe"
    ClearErrors
    ExecWait '"$1" -NoLogo -NoProfile -NonInteractive -WindowStyle Hidden -Command "$$ErrorActionPreference = $\'Stop$\'; try { $$exe = Join-Path $$env:PUNTEROLA_SETUP_DIR $\'punterola-app.exe$\'; foreach ($$p in (Get-Process -Name punterola-app -ErrorAction SilentlyContinue)) { if ($$p.Path -eq $$exe -and !$$p.HasExited) { [void]$$p.CloseMainWindow(); if (!$$p.WaitForExit(6000)) { exit 1 } } }; exit 0 } catch { exit 1 }"' $0
    ${If} ${Errors}
    ${OrIf} $0 != 0
        !insertmacro StopWith AppRunning 4
    ${EndIf}
!macroend

Function .onInit
    SetShellVarContext current
    SetRegView 64
    Call ValidateDir
FunctionEnd

Function un.onInit
    SetShellVarContext current
    SetRegView 64
    Call un.ValidateDir
FunctionEnd

Section "Punterola"
    ReadRegStr $5 HKCU "${UNKEY}" "InstallLocation"
    ${If} $5 != ""
    ${AndIf} $5 != $INSTDIR
        Goto destination_in_use
    ${EndIf}
    ${If} $5 == $INSTDIR
    ${AndIf} ${FileExists} "$INSTDIR\Uninstall.exe"
        !insertmacro CloseApp
        ; The uninstaller runs in place so the installer can wait for its result.
        ; Remove its executable only after it has exited.
        ClearErrors
        ExecWait '"$INSTDIR\Uninstall.exe" /S /UPGRADE _?=$INSTDIR' $0
        IfErrors install_failed
        StrCmp $0 0 0 install_failed
        Delete "$INSTDIR\Uninstall.exe"
        IfErrors install_failed
    ${EndIf}

    IfFileExists "$INSTDIR\Uninstall.exe" destination_in_use
    !include "check-files.nsh"
    SetOutPath "$INSTDIR"
    SetOverwrite off
    ClearErrors
    File /r "payload\*"
    IfErrors install_failed
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    IfErrors install_failed
    CreateShortcut "$SMPROGRAMS\Punterola.lnk" "$INSTDIR\punterola-app.exe" "" "$INSTDIR\punterola-app.exe"
    WriteRegStr HKCU "${UNKEY}" "DisplayName" "Punterola"
    WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "${APP_VERSION}"
    WriteRegStr HKCU "${UNKEY}" "Publisher" "Punterola contributors"
    WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\punterola-app.exe"
    WriteRegStr HKCU "${UNKEY}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegStr HKCU "${UNKEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
    WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
    WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1
    IfErrors install_failed
    Goto done
    destination_in_use:
        !insertmacro StopWith DestinationInUse 5
    install_failed:
        !insertmacro StopWith InstallFailed 6
    done:
SectionEnd

Section "Uninstall"
    !insertmacro CloseApp
    SetOutPath "$TEMP"
    ClearErrors
    !include "remove-files.nsh"
    ${GetParameters} $R0
    ClearErrors
    ${GetOptions} $R0 "/UPGRADE" $R1
    ${If} ${Errors}
        ClearErrors
        Delete "$INSTDIR\Uninstall.exe"
        IfErrors remove_failed
    ${EndIf}
    ReadRegStr $0 HKCU "${UNKEY}" "InstallLocation"
    ${If} $0 == $INSTDIR
        DeleteRegKey HKCU "${UNKEY}"
        Delete "$SMPROGRAMS\Punterola.lnk"
    ${EndIf}
    RMDir "$INSTDIR"
    SetErrorLevel 0
    Goto done
    remove_failed:
        !insertmacro StopWith RemoveFailed 7
    done:
SectionEnd
