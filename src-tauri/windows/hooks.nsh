; EG AFET yükleyici kancaları (Tauri NSIS).
; Uygulamanın eski adı "EG ACIL" idi. Eski kurulum bulunursa, iki kopya kalmasın diye sessizce kaldırılır.
; Kaldırıcı /DELETEAPPDATA verilmedikçe ayarları ve veri klasörünü silmez; uygulama kimliği aynı olduğundan
; ayarlar (veri klasörünün yeri dahil) yeni sürümde aynen kullanılır.
!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $R9 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\EG ACIL" "UninstallString"
  StrCmp $R9 "" egafet_old_done
    DetailPrint "Eski EG ACIL kurulumu kaldırılıyor (veriler korunur)…"
    ExecWait '$R9 /S'
  egafet_old_done:
!macroend
