; Aparência do Tensora nas telas do instalador.
!define MUI_BGCOLOR "050505"
!define MUI_TEXTCOLOR "FAFAFA"
; Sem isto, o Windows ignora a cor do texto das opções da tela final, que ficam pretas no fundo escuro.
!define MUI_FORCECLASSICCONTROLS
!define MUI_WELCOMEPAGE_TITLE "$(welcomeTitle)"
!define MUI_WELCOMEPAGE_TEXT "$(welcomeText)"
!define MUI_CUSTOMFUNCTION_GUIINIT PreferUpdate

; O Tauri insere este trecho fora das seções e depois de declarar as próprias variáveis.
; Por isso a função que depende delas fica aqui.
!macro NSIS_HOOK_PREFINISHPAGE
  ; Com uma versão anterior instalada, já deixa marcado "Atualizar" em vez de "Desinstalar".
  Function PreferUpdate
    ReadRegStr $0 SHCTX "${UNINSTKEY}" "DisplayVersion"
    ${If} $0 != ""
      nsis_tauri_utils::SemverCompare "${VERSION}" $0
      Pop $1
      ${If} $1 = 1
        StrCpy $ReinstallPageCheck 2
      ${EndIf}
    ${EndIf}
  FunctionEnd
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    ; Nome e ícone que o app registra para as notificações do Windows.
    DeleteRegKey HKCU "Software\Classes\AppUserModelId\${BUNDLEID}"
    ; O login do GitHub fica no cofre do Windows, fora da pasta de dados. O nome segue SECRETS, em lib.rs.
    ${If} $DeleteAppDataCheckboxState = 1
      nsExec::Exec '"$SYSDIR\cmdkey.exe" /delete:github.${BUNDLEID}'
      Pop $0
    ${EndIf}
  ${EndIf}
!macroend
