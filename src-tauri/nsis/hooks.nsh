; Étapes propres à VECTOR, appelées par installer.nsi.
!include "WinVer.nsh"

!define VECTOR_DONNEES "$LOCALAPPDATA\VECTOR"

; Demande à VECTOR de se fermer comme le ferait l'utilisateur : la sortie passe au neutre, la manette
; virtuelle est retirée, et un réglage non enregistré fait apparaître la question habituelle.
; Après 10 s, l'étape suivante de Tauri prend le relais et propose de forcer la fermeture.
; La première classe est celle de VECTOR (win.rs), la seconde celle des versions antérieures à la 0.3.0.
!macro VECTOR_FERMER
  Push $0
  Push $1
  StrCpy $1 0
  ${Do}
    FindWindow $0 "VectorFenetre" "VECTOR"
    ${If} $0 = 0
      FindWindow $0 "Window Class" "VECTOR"
    ${EndIf}
    ${If} $0 = 0
      ${ExitDo}
    ${EndIf}
    ${If} $1 = 0
      DetailPrint "Fermeture de VECTOR..."
      SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=2000
    ${EndIf}
    Sleep 250
    IntOp $1 $1 + 1
  ${LoopUntil} $1 >= 40
  ${If} $1 > 0
    Sleep 500 ; la fenêtre disparaît un peu avant la fin du programme
  ${EndIf}
  Pop $1
  Pop $0
!macroend

!macro NSIS_HOOK_PREINSTALL
  ${IfNot} ${AtLeastWin10}
    MessageBox MB_ICONSTOP "VECTOR demande Windows 10 ou Windows 11, en version 64 bits." /SD IDOK
    Abort
  ${EndIf}
  !insertmacro VECTOR_FERMER
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; Simple information : VECTOR n'installe jamais de pilote.
  ReadRegStr $0 HKLM "SYSTEM\CurrentControlSet\Services\ViGEmBus" "ImagePath"
  ${If} $0 == ""
    DetailPrint "ViGEmBus absent : VECTOR fonctionne, sans la sortie vers les jeux."
  ${Else}
    DetailPrint "ViGEmBus présent : la sortie vers les jeux est possible."
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro VECTOR_FERMER
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; VECTOR fermé de force pendant la sortie : plus personne ne rendra la manette.
  ${If} $UpdateMode <> 1
  ${AndIf} ${FileExists} "${VECTOR_DONNEES}\masquage.json"
    MessageBox MB_ICONINFORMATION "Votre manette est peut-être encore cachée aux jeux. Ouvrez « HidHide Configuration Client », décochez « Enable device hiding », puis rebranchez-la." /SD IDOK
  ${EndIf}
  ; Seulement si la case « Supprimer les données » a été cochée, jamais pendant une mise à jour.
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    RMDir /r "${VECTOR_DONNEES}"
  ${EndIf}
!macroend
