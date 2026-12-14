Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
RequestExecutionLevel user

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"

!ifndef SOURCE
  !define SOURCE "..\target\release\officego.exe"
!endif
!ifndef OUTFILE
  !define OUTFILE "..\target\release\OfficeGo-setup.exe"
!endif
!getdllversion "${SOURCE}" EXE_
!define VERSION "${EXE_1}.${EXE_2}.${EXE_3}"

!define PRODUCT "OfficeGo"
!define BINARY "officego.exe"
!define APP_ID "dev.officego.app"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT}"
!define PRODUCT_KEY "Software\${PRODUCT}\${PRODUCT}"
!define APP_ID_KEY "Software\Classes\AppUserModelId\${APP_ID}"
!define CLOSE_TRIES 40
!define CLOSE_PAUSE 250

Name "${PRODUCT}"
BrandingText "${PRODUCT} ${VERSION}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\${PRODUCT}"
InstallDirRegKey HKCU "${PRODUCT_KEY}" ""

Var Passive
Var Update

!define MUI_ICON "..\assets\icon.ico"
!define MUI_UNICON "..\assets\icon.ico"
!define MUI_ABORTWARNING
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "cabecera.bmp"
!define MUI_HEADERIMAGE_BITMAP_STRETCH AspectFitHeight
!define MUI_HEADERIMAGE_UNBITMAP "cabecera.bmp"
!define MUI_HEADERIMAGE_UNBITMAP_STRETCH AspectFitHeight
!define MUI_WELCOMEFINISHPAGE_BITMAP "lateral.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP_STRETCH FitControl

!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipWhenPassive
!define MUI_WELCOMEPAGE_TITLE "$(welcomeTitle)"
!define MUI_WELCOMEPAGE_TEXT "$(welcomeText)"
!insertmacro MUI_PAGE_WELCOME
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipWhenPassive
!insertmacro MUI_PAGE_DIRECTORY
!define MUI_PAGE_HEADER_TEXT "$(installingTitle)"
!define MUI_PAGE_HEADER_SUBTEXT "$(installingText)"
!insertmacro MUI_PAGE_INSTFILES
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipWhenPassive
!define MUI_FINISHPAGE_TITLE "$(finishTitle)"
!define MUI_FINISHPAGE_TEXT "$(finishText)"
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "$(runOfficeGo)"
!define MUI_FINISHPAGE_RUN_FUNCTION Launch
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(desktopShortcut)"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION CreateDesktopShortcut
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "English"

LangString desktopShortcut ${LANG_SPANISH} "Crear un acceso directo en el escritorio"
LangString desktopShortcut ${LANG_ENGLISH} "Create a desktop shortcut"
LangString appRunning ${LANG_SPANISH} "OfficeGo está abierto. Ciérralo y pulsa Reintentar."
LangString appRunning ${LANG_ENGLISH} "OfficeGo is open. Close it and press Retry."
LangString welcomeTitle ${LANG_SPANISH} "Bienvenido a OfficeGo ${VERSION}"
LangString welcomeTitle ${LANG_ENGLISH} "Welcome to OfficeGo ${VERSION}"
LangString welcomeText ${LANG_SPANISH} "Instala Microsoft Office directo de los servidores de Microsoft, con lo que tú elijas.$\r$\n$\r$\nOfficeGo se instala solo para tu usuario, sin pedir permisos de administrador.$\r$\n$\r$\nPulsa Siguiente para continuar."
LangString welcomeText ${LANG_ENGLISH} "Installs Microsoft Office straight from Microsoft's servers, with what you choose.$\r$\n$\r$\nOfficeGo installs just for your user, without asking for admin rights.$\r$\n$\r$\nPress Next to continue."
LangString installingTitle ${LANG_SPANISH} "Instalando OfficeGo"
LangString installingTitle ${LANG_ENGLISH} "Installing OfficeGo"
LangString installingText ${LANG_SPANISH} "Solo tarda unos segundos."
LangString installingText ${LANG_ENGLISH} "It only takes a few seconds."
LangString finishTitle ${LANG_SPANISH} "OfficeGo está listo"
LangString finishTitle ${LANG_ENGLISH} "OfficeGo is ready"
LangString finishText ${LANG_SPANISH} "Ya puedes instalar Office desde OfficeGo. También lo encuentras en el menú Inicio."
LangString finishText ${LANG_ENGLISH} "You can now install Office from OfficeGo. You will also find it in the Start menu."
LangString runOfficeGo ${LANG_SPANISH} "Abrir OfficeGo"
LangString runOfficeGo ${LANG_ENGLISH} "Open OfficeGo"

VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=${LANG_ENGLISH} "ProductName" "${PRODUCT}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "FileDescription" "${PRODUCT}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=${LANG_ENGLISH} "LegalCopyright" "MIT"

Function .onInit
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/P" $R1
  ${IfNot} ${Errors}
    StrCpy $Passive 1
    SetAutoClose true
  ${EndIf}
  ClearErrors
  ${GetOptions} $R0 "/UPDATE" $R1
  ${IfNot} ${Errors}
    StrCpy $Update 1
  ${EndIf}
FunctionEnd

Function SkipWhenPassive
  ${If} $Passive == 1
  ${OrIf} ${Silent}
    Abort
  ${EndIf}
FunctionEnd

Function WaitForClose
  retry:
  StrCpy $R2 0
  ${Do}
    Delete "$INSTDIR\${BINARY}"
    ${IfNot} ${FileExists} "$INSTDIR\${BINARY}"
      Return
    ${EndIf}
    IntOp $R2 $R2 + 1
    Sleep ${CLOSE_PAUSE}
  ${LoopUntil} $R2 >= ${CLOSE_TRIES}
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(appRunning)" /SD IDCANCEL IDRETRY retry
  Abort
FunctionEnd

Function Launch
  Exec '"$INSTDIR\${BINARY}"'
FunctionEnd

Function CreateDesktopShortcut
  CreateShortcut "$DESKTOP\${PRODUCT}.lnk" "$INSTDIR\${BINARY}"
FunctionEnd

Section
  SetOutPath "$INSTDIR"
  Call WaitForClose
  File "/oname=${BINARY}" "${SOURCE}"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  ${If} $Update != 1
    CreateShortcut "$SMPROGRAMS\${PRODUCT}.lnk" "$INSTDIR\${BINARY}"
  ${EndIf}
  RMDir /r "$LOCALAPPDATA\${APP_ID}"
  WriteRegStr HKCU "${PRODUCT_KEY}" "" "$INSTDIR"
  WriteRegStr HKCU "${APP_ID_KEY}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" '"$INSTDIR\${BINARY}"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${PRODUCT}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" '"$INSTDIR"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "MainBinaryName" "${BINARY}"
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0
SectionEnd

Function .onInstSuccess
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "/R" $R1
  ${IfNot} ${Errors}
  ${AndIf} $Passive == 1
    Call Launch
  ${EndIf}
FunctionEnd

Section "Uninstall"
  Delete "$INSTDIR\${BINARY}"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${PRODUCT}.lnk"
  Delete "$DESKTOP\${PRODUCT}.lnk"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "${APP_ID_KEY}"
  DeleteRegKey HKCU "${PRODUCT_KEY}"
  DeleteRegKey /ifempty HKCU "Software\${PRODUCT}"
SectionEnd
