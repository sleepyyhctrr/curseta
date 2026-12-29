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
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "PortugueseBR"
!insertmacro MUI_LANGUAGE "Polish"
!insertmacro MUI_LANGUAGE "Turkish"
!insertmacro MUI_LANGUAGE "Japanese"
!insertmacro MUI_LANGUAGE "Korean"
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "TradChinese"
!insertmacro MUI_LANGUAGE "Russian"

LangString RunPunterola ${LANG_ENGLISH} "Run Punterola"
LangString RunPunterola ${LANG_SPANISH} "Ejecutar Punterola"
LangString RunPunterola ${LANG_GERMAN} "Punterola starten"
LangString RunPunterola ${LANG_FRENCH} "Lancer Punterola"
LangString RunPunterola ${LANG_ITALIAN} "Avvia Punterola"
LangString RunPunterola ${LANG_PORTUGUESEBR} "Executar Punterola"
LangString RunPunterola ${LANG_POLISH} "Uruchom Punterola"
LangString RunPunterola ${LANG_TURKISH} "Punterola’yı çalıştır"
LangString RunPunterola ${LANG_JAPANESE} "Punterola を起動"
LangString RunPunterola ${LANG_KOREAN} "Punterola 실행"
LangString RunPunterola ${LANG_SIMPCHINESE} "运行 Punterola"
LangString RunPunterola ${LANG_TRADCHINESE} "執行 Punterola"
LangString RunPunterola ${LANG_RUSSIAN} "Запустить Punterola"

LangString UnsafePath ${LANG_ENGLISH} "Choose a regular installation directory outside the Punterola and Curseta data folders."
LangString UnsafePath ${LANG_SPANISH} "Elige una carpeta de instalación normal, fuera de las carpetas de datos de Punterola y Curseta."
LangString UnsafePath ${LANG_GERMAN} "Wähle einen normalen Installationsordner außerhalb der Datenordner von Punterola und Curseta."
LangString UnsafePath ${LANG_FRENCH} "Choisissez un dossier d’installation normal, hors des dossiers de données de Punterola et Curseta."
LangString UnsafePath ${LANG_ITALIAN} "Scegli una normale cartella di installazione al di fuori delle cartelle dati di Punterola e Curseta."
LangString UnsafePath ${LANG_PORTUGUESEBR} "Escolha uma pasta de instalação normal, fora das pastas de dados do Punterola e Curseta."
LangString UnsafePath ${LANG_POLISH} "Wybierz zwykły folder instalacji poza folderami danych Punterola i Curseta."
LangString UnsafePath ${LANG_TURKISH} "Punterola ve Curseta veri klasörlerinin dışında normal bir kurulum klasörü seç."
LangString UnsafePath ${LANG_JAPANESE} "Punterola と Curseta のデータフォルダー以外の通常のインストール先を選んでください。"
LangString UnsafePath ${LANG_KOREAN} "Punterola 및 Curseta 데이터 폴더 밖의 일반 설치 폴더를 선택하세요."
LangString UnsafePath ${LANG_SIMPCHINESE} "请选择 Punterola 和 Curseta 数据文件夹以外的常规安装目录。"
LangString UnsafePath ${LANG_TRADCHINESE} "請選擇 Punterola 和 Curseta 資料資料夾以外的一般安裝目錄。"
LangString UnsafePath ${LANG_RUSSIAN} "Выбери обычную папку установки вне папок данных Punterola и Curseta."

LangString DestinationInUse ${LANG_ENGLISH} "The destination already contains files in use by Punterola. Uninstall the existing copy or choose another folder."
LangString DestinationInUse ${LANG_SPANISH} "El destino ya contiene archivos que usa Punterola. Desinstala la copia existente o elige otra carpeta."
LangString DestinationInUse ${LANG_GERMAN} "Der Zielordner enthält bereits Dateien, die von Punterola verwendet werden. Deinstalliere die vorhandene Kopie oder wähle einen anderen Ordner."
LangString DestinationInUse ${LANG_FRENCH} "La destination contient déjà des fichiers utilisés par Punterola. Désinstallez la copie existante ou choisissez un autre dossier."
LangString DestinationInUse ${LANG_ITALIAN} "La destinazione contiene già file usati da Punterola. Disinstalla la copia esistente o scegli un’altra cartella."
LangString DestinationInUse ${LANG_PORTUGUESEBR} "O destino já contém arquivos usados pelo Punterola. Desinstale a cópia existente ou escolha outra pasta."
LangString DestinationInUse ${LANG_POLISH} "Miejsce docelowe zawiera już pliki używane przez Punterola. Odinstaluj istniejącą kopię lub wybierz inny folder."
LangString DestinationInUse ${LANG_TURKISH} "Hedef klasör zaten Punterola tarafından kullanılan dosyalar içeriyor. Mevcut kopyayı kaldır veya başka bir klasör seç."
LangString DestinationInUse ${LANG_JAPANESE} "インストール先にはすでに Punterola が使用中のファイルがあります。既存のコピーをアンインストールするか、別のフォルダーを選んでください。"
LangString DestinationInUse ${LANG_KOREAN} "대상 폴더에 이미 Punterola가 사용 중인 파일이 있습니다. 기존 사본을 제거하거나 다른 폴더를 선택하세요."
LangString DestinationInUse ${LANG_SIMPCHINESE} "目标文件夹已包含 Punterola 正在使用的文件。请先卸载现有副本或选择其他文件夹。"
LangString DestinationInUse ${LANG_TRADCHINESE} "目標資料夾已包含 Punterola 正在使用的檔案。請先解除安裝現有複本或選擇其他資料夾。"
LangString DestinationInUse ${LANG_RUSSIAN} "Папка назначения уже содержит файлы, используемые Punterola. Удали существующую копию или выбери другую папку."

LangString AppRunning ${LANG_ENGLISH} "Punterola could not close. Close it and run this again."
LangString AppRunning ${LANG_SPANISH} "No se pudo cerrar Punterola. Cierra la aplicación y vuelve a intentarlo."
LangString AppRunning ${LANG_GERMAN} "Punterola konnte nicht geschlossen werden. Schließe die App und versuche es erneut."
LangString AppRunning ${LANG_FRENCH} "Punterola n’a pas pu se fermer. Fermez l’application et réessayez."
LangString AppRunning ${LANG_ITALIAN} "Impossibile chiudere Punterola. Chiudi l’app e riprova."
LangString AppRunning ${LANG_PORTUGUESEBR} "Não foi possível fechar o Punterola. Feche o app e tente novamente."
LangString AppRunning ${LANG_POLISH} "Nie udało się zamknąć Punterola. Zamknij aplikację i spróbuj ponownie."
LangString AppRunning ${LANG_TURKISH} "Punterola kapatılamadı. Uygulamayı kapat ve yeniden dene."
LangString AppRunning ${LANG_JAPANESE} "Punterola を終了できませんでした。閉じてからもう一度実行してください。"
LangString AppRunning ${LANG_KOREAN} "Punterola를 종료할 수 없습니다. 앱을 닫고 다시 시도하세요."
LangString AppRunning ${LANG_SIMPCHINESE} "无法关闭 Punterola。请关闭应用后重试。"
LangString AppRunning ${LANG_TRADCHINESE} "無法關閉 Punterola。請關閉應用程式後重試。"
LangString AppRunning ${LANG_RUSSIAN} "Не удалось закрыть Punterola. Закрой приложение и попробуй снова."

LangString InstallFailed ${LANG_ENGLISH} "Punterola could not finish installing."
LangString InstallFailed ${LANG_SPANISH} "No se pudo terminar de instalar Punterola."
LangString InstallFailed ${LANG_GERMAN} "Die Installation von Punterola konnte nicht abgeschlossen werden."
LangString InstallFailed ${LANG_FRENCH} "L’installation de Punterola n’a pas pu se terminer."
LangString InstallFailed ${LANG_ITALIAN} "Impossibile completare l’installazione di Punterola."
LangString InstallFailed ${LANG_PORTUGUESEBR} "Não foi possível concluir a instalação do Punterola."
LangString InstallFailed ${LANG_POLISH} "Nie udało się ukończyć instalacji Punterola."
LangString InstallFailed ${LANG_TURKISH} "Punterola kurulumu tamamlanamadı."
LangString InstallFailed ${LANG_JAPANESE} "Punterola のインストールを完了できませんでした。"
LangString InstallFailed ${LANG_KOREAN} "Punterola 설치를 완료할 수 없습니다."
LangString InstallFailed ${LANG_SIMPCHINESE} "无法完成 Punterola 的安装。"
LangString InstallFailed ${LANG_TRADCHINESE} "無法完成 Punterola 的安裝。"
LangString InstallFailed ${LANG_RUSSIAN} "Не удалось завершить установку Punterola."

LangString RemoveFailed ${LANG_ENGLISH} "Some program files could not be removed. Close Punterola and try again."
LangString RemoveFailed ${LANG_SPANISH} "No se pudieron eliminar algunos archivos del programa. Cierra Punterola y vuelve a intentarlo."
LangString RemoveFailed ${LANG_GERMAN} "Einige Programmdateien konnten nicht entfernt werden. Schließe Punterola und versuche es erneut."
LangString RemoveFailed ${LANG_FRENCH} "Certains fichiers du programme n’ont pas pu être supprimés. Fermez Punterola et réessayez."
LangString RemoveFailed ${LANG_ITALIAN} "Impossibile rimuovere alcuni file del programma. Chiudi Punterola e riprova."
LangString RemoveFailed ${LANG_PORTUGUESEBR} "Não foi possível remover alguns arquivos do programa. Feche o Punterola e tente novamente."
LangString RemoveFailed ${LANG_POLISH} "Nie udało się usunąć niektórych plików programu. Zamknij Punterola i spróbuj ponownie."
LangString RemoveFailed ${LANG_TURKISH} "Bazı program dosyaları kaldırılamadı. Punterola’yı kapat ve yeniden dene."
LangString RemoveFailed ${LANG_JAPANESE} "一部のプログラムファイルを削除できませんでした。Punterola を閉じてからもう一度お試しください。"
LangString RemoveFailed ${LANG_KOREAN} "일부 프로그램 파일을 제거할 수 없습니다. Punterola를 닫고 다시 시도하세요."
LangString RemoveFailed ${LANG_SIMPCHINESE} "无法删除某些程序文件。请关闭 Punterola 后重试。"
LangString RemoveFailed ${LANG_TRADCHINESE} "無法刪除某些程式檔案。請關閉 Punterola 後重試。"
LangString RemoveFailed ${LANG_RUSSIAN} "Не удалось удалить некоторые файлы программы. Закрой Punterola и попробуй снова."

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
