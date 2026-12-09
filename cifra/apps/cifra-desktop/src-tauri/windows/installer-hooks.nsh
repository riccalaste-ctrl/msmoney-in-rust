; Cifra Desktop usa %LOCALAPPDATA%\Cifra per il vault cifrato.
; L'installazione per-utente deve restare separata e non deve mai
; sovrapporsi alla cartella dati né alla vecchia installazione "Cifra".
!macro NSIS_HOOK_PREINSTALL
  StrCpy $INSTDIR "$LOCALAPPDATA\Programs\Cifra Desktop"
  CreateDirectory "$INSTDIR"
  SetOutPath "$INSTDIR"
!macroend
