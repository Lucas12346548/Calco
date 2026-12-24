Unicode true
!ifndef VERSION
  !define VERSION "1.1.0"
!endif
!define NAME "Calco"
!define UKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAME}"

!include "MUI2.nsh"
!include "x64.nsh"
!include "FileFunc.nsh"

Name "${NAME}"
OutFile "..\dist\${NAME}-${VERSION}-Installateur.exe"
InstallDir "$LOCALAPPDATA\Programs\${NAME}"
RequestExecutionLevel user
ManifestDPIAware true
SetCompressor /SOLID lzma
BrandingText "${NAME} ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=1036 "ProductName" "${NAME}"
VIAddVersionKey /LANG=1036 "FileDescription" "Installation de ${NAME}"
VIAddVersionKey /LANG=1036 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1036 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=1036 "LegalCopyright" ""

!define MUI_ICON "..\assets\calco.ico"
!define MUI_UNICON "..\assets\calco.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "bandeau.bmp"
!define MUI_ABORTWARNING_CANCEL_DEFAULT

!define MUI_WELCOMEPAGE_TITLE "Installer Calco"
!define MUI_WELCOMEPAGE_TEXT "Calco est une calculatrice légère pour Windows 10 et 11.$\r$\n$\r$\nElle s'installe dans ton compte, sans droits administrateur.$\r$\n$\r$\nClique sur Installer pour commencer."
!define MUI_PAGE_CUSTOMFUNCTION_SHOW WelcomeShow
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TITLE "Calco est installé"
!define MUI_FINISHPAGE_TEXT "Tu le retrouves dans le menu Démarrer."
!define MUI_FINISHPAGE_RUN "$INSTDIR\Calco.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Ouvrir Calco"
!define MUI_FINISHPAGE_SHOWREADME
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Mettre un raccourci sur le bureau"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION DesktopShortcut
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "French"

Function WelcomeShow
  GetDlgItem $0 $HWNDPARENT 1
  SendMessage $0 ${WM_SETTEXT} 0 "STR:Installer"
FunctionEnd

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Calco demande un Windows 64 bits."
    Abort
  ${EndIf}
FunctionEnd

Function DesktopShortcut
  CreateShortcut "$DESKTOP\${NAME}.lnk" "$INSTDIR\Calco.exe"
FunctionEnd

; Ferme Calco s'il tourne, sinon Windows bloque le remplacement du fichier.
!macro CloseApp
  StrCpy $1 0
  ${Do}
    FindWindow $0 "CalcoWindow"
    ${If} $0 = 0
    ${OrIf} $1 > 20
      ${ExitDo}
    ${EndIf}
    SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=1000
    Sleep 150
    IntOp $1 $1 + 1
  ${Loop}
!macroend

; Un programme qui vient de se fermer garde son fichier un court instant.
!macro FreeFile PATH
  StrCpy $1 0
  ${DoWhile} ${FileExists} "${PATH}"
    ClearErrors
    Delete "${PATH}"
    ${IfNot} ${Errors}
      ${ExitDo}
    ${EndIf}
    IntOp $1 $1 + 1
    ${If} $1 > 40
      ${ExitDo}
    ${EndIf}
    Sleep 250
  ${Loop}
!macroend

Section "Calco"
  !insertmacro CloseApp
  SetOutPath "$INSTDIR"
  !insertmacro FreeFile "$INSTDIR\Calco.exe"
  !insertmacro FreeFile "$INSTDIR\Calco-maj.exe"
  File "..\dist\Calco.exe"
  File "..\dist\Calco-maj.exe"
  WriteUninstaller "$INSTDIR\Desinstaller.exe"
  CreateShortcut "$SMPROGRAMS\${NAME}.lnk" "$INSTDIR\Calco.exe"
  WriteRegStr HKCU "${UKEY}" "DisplayName" "${NAME}"
  WriteRegStr HKCU "${UKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UKEY}" "DisplayIcon" "$INSTDIR\Calco.exe"
  WriteRegStr HKCU "${UKEY}" "Publisher" "Lucas"
  WriteRegStr HKCU "${UKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UKEY}" "UninstallString" '"$INSTDIR\Desinstaller.exe"'
  WriteRegStr HKCU "${UKEY}" "QuietUninstallString" '"$INSTDIR\Desinstaller.exe" /S'
  WriteRegDWORD HKCU "${UKEY}" "EstimatedSize" 1100
  WriteRegDWORD HKCU "${UKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UKEY}" "NoRepair" 1
  ; Mise à jour depuis Calco : l'installation est silencieuse, puis Calco se rouvre.
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/RELANCER" $1
  ${IfNot} ${Errors}
    Exec '"$INSTDIR\Calco.exe"'
  ${EndIf}
SectionEnd

Section "Uninstall"
  !insertmacro CloseApp
  !insertmacro FreeFile "$INSTDIR\Calco.exe"
  !insertmacro FreeFile "$INSTDIR\Calco-maj.exe"
  Delete "$INSTDIR\Desinstaller.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${NAME}.lnk"
  Delete "$DESKTOP\${NAME}.lnk"
  RMDir /r "$LOCALAPPDATA\${NAME}"
  DeleteRegKey HKCU "Software\${NAME}"
  DeleteRegKey HKCU "${UKEY}"
SectionEnd
