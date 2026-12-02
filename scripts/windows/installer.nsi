; WaxLab DJ Windows Installer (NSIS Modern UI)
Unicode True

!include "MUI2.nsh"

!ifndef VERSION
  !define VERSION "1.7.0"
!endif

!define APP_NAME "WaxLab DJ"
!define APP_EXE "WaxLabDJ.exe"
!define CLI_EXE "waxlab-dj-cli.exe"
!define REG_UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\WaxLabDJ"

Name "${APP_NAME} ${VERSION}"
OutFile "/src/build/windows/WaxLabDJ-${VERSION}-windows-x86_64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\WaxLab DJ"
InstallDirRegKey HKCU "${REG_UNINSTALL}" "InstallLocation"
RequestExecutionLevel user

!define MUI_ABORTWARNING
!define MUI_ICON "/src/assets/icon.ico"
!define MUI_UNICON "/src/assets/icon.ico"

; Installer pages
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!insertmacro MUI_PAGE_FINISH

; Uninstaller pages
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "PortugueseBR"

Section "WaxLab DJ" SecMain
    SetOutPath "$INSTDIR"
    File "/src/build/windows/${APP_EXE}"
    File "/src/build/windows/${CLI_EXE}"
    File "/src/build/windows/WebView2Loader.dll"
    File "/src/build/windows/DirectML.dll"

    WriteUninstaller "$INSTDIR\Uninstall.exe"

    ; Start Menu shortcuts
    CreateDirectory "$SMPROGRAMS\${APP_NAME}"
    CreateShortcut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0
    CreateShortcut "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe"

    ; Desktop shortcut
    CreateShortcut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0

    ; Add/Remove Programs metadata
    WriteRegStr HKCU "${REG_UNINSTALL}" "DisplayName" "${APP_NAME}"
    WriteRegStr HKCU "${REG_UNINSTALL}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${REG_UNINSTALL}" "Publisher" "WaxLab DJ"
    WriteRegStr HKCU "${REG_UNINSTALL}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${REG_UNINSTALL}" "DisplayIcon" "$INSTDIR\${APP_EXE}"
    WriteRegStr HKCU "${REG_UNINSTALL}" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
    WriteRegDWORD HKCU "${REG_UNINSTALL}" "NoModify" 1
    WriteRegDWORD HKCU "${REG_UNINSTALL}" "NoRepair" 1
SectionEnd

Section "Uninstall"
    Delete "$DESKTOP\${APP_NAME}.lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk"
    RMDir "$SMPROGRAMS\${APP_NAME}"

    Delete "$INSTDIR\${APP_EXE}"
    Delete "$INSTDIR\${CLI_EXE}"
    Delete "$INSTDIR\WebView2Loader.dll"
    Delete "$INSTDIR\DirectML.dll"
    Delete "$INSTDIR\Uninstall.exe"
    RMDir "$INSTDIR"

    DeleteRegKey HKCU "${REG_UNINSTALL}"
SectionEnd
