# CLAUDE.md

Projenin tüm kuralları, komutları ve mimari notları AGENTS.md dosyasındadır (diğer yapay zekâ araçlarıyla ortak):

@AGENTS.md

## Claude Code'a özel notlar

- Kullanıcıyla Türkçe konuşun; kod yorumları ve commit mesajları Türkçe olabilir.
- Windows + Git Bash ortamı: Rust komutlarından önce `export PATH="$HOME/.cargo/bin:$PATH"`.
- Arayüz önizlemesi için `.claude/launch.json` içinde `eg-acil-web` yapılandırması vardır (Vite, port 1420).
- Büyük çeviri eklemelerinde `scripts/i18n_gen.py` dosyasının sonundaki `def nest` satırından hemen önce yeni bir `add(...)` bloğu açın.
- Son kullanıcı için yükleyici: `npm run release` (eski sürümleri siler, derler, yeni `.exe`'yi `release/` klasörüne koyar; git'e girmez).
- Uygulamanın adı **EG AFET** (eski: EG ACİL). Kimlik ve depolama önekleri bilerek eski adla kaldı (DECISIONS K15).
