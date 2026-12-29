# Geliştirme akışı ve tarifler

## Ortam

- Node.js 22+, Rust (stable, `rustup`), Windows'ta WebView2 (Windows 11'de hazır) ve MSVC Build Tools.
- Linux: `libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev` (CI dosyasına bakın: `.github/workflows/release.yml`).
- Python 3 yalnızca yardımcı betikler için (`scripts/`), bağımlılık gerektirmez.

## Klasör haritası

```
EG AFET/
├─ src/                    Svelte arayüzü
│  ├─ App.svelte           kabuk: üst çubuk, kenar çubuğu, sayfa, bildirimler
│  ├─ app.css              tema değişkenleri, .btn/.input/.card sınıfları
│  ├─ lib/api.ts           call() / tryCall() / on()
│  ├─ lib/i18n/            tr.json, en.json (ÜRETİLİR) + t(), loc(), fmt*
│  ├─ lib/stores/          app, packages, settings, toast
│  ├─ lib/components/      ortak bileşenler (+ tools/ altında acil durum araçları)
│  ├─ lib/pages/           iki bölümde ortak sayfalar
│  └─ routes/{dunya,turkiye}/  bölüme özel sayfalar
├─ src-tauri/src/          Rust çekirdek (bkz. ARCHITECTURE.md)
├─ catalog/                paket katalogları ve il listesi (JSON, uygulamaya gömülür)
├─ content/                gömülü rehber metinleri
├─ public/map/             gömülü glifler ve harita simgeleri
├─ scripts/                i18n_gen.py, build_turkiye_pack.py
└─ tests/                  Vitest testleri
```

## Tarifler

### Yeni çeviri metni
1. `scripts/i18n_gen.py` içinde `def nest` satırından önce: `add('bolum', {'anahtar': ('Türkçe', 'English')})`
2. `python scripts/i18n_gen.py src/lib/i18n`
3. Kodda `t('bolum.anahtar', { degisken })` — metinde `{degisken}` yer tutucusu.

### Yeni indirilebilir paket
1. `catalog/turkiye.json` veya `catalog/world.json` içine kayıt ekleyin (`id`, `kind`, `title`, `size`, `url`, `sha256` veya `import`).
2. Rust tarafında yeni bir `import.what` ise `turkiye.rs → run_import` eşleşmesine ve
   `packages.rs → remove` (kaldırınca silinecek kayıtlar) içine ekleyin.
3. Paketi kullanan sayfanın boş durumuna `<DownloadPanel ids={['yeni-id']} />` ekleyin.
4. Yeni alan adı varsa `net.rs → ALLOWED_HOSTS`; lisansı `THIRD_PARTY_NOTICES.md`'ye yazın.

### Yeni Tauri komutu
1. Rust fonksiyonu `#[tauri::command]` ile `lib.rs`'ye; `generate_handler![…]` listesine ekleyin.
2. Hata dönüşü `Result<T, String>`; mesajlar Türkçe ve kullanıcıya anlaşılır olmalı (arayüz `toast.error` ile gösterir).
3. Arayüzde `call<T>('komut_adi', { camelCaseArg })`.

### Yeni sayfa
1. Bileşeni `lib/pages` (ortak) veya `routes/<bölüm>` altına koyun; üstte `<PageHeader>`.
2. `App.svelte` sayfa eşlemesi ve `Sidebar.svelte` menüsüne ekleyin; başlık metinlerini i18n'e ekleyin.

### Uzun süren yeni iş
`tasks.rs` içinde yeni `Job` türü veya mevcut `Job::Import` kullanın; ilerleme için `Progress::bytes/message`,
durdurma için `stop` bayrağını döngülerde kontrol edin ve `Outcome::Interrupted` döndürün.

## Test ve doğrulama

| Katman | Nerede | Not |
|---|---|---|
| i18n eşleşmesi, kullanılan anahtarlar | `tests/i18n.test.ts` | yeni `t()` anahtarı eklemeyi unutursanız bu test düşer |
| Tema kontrastı, coğrafya, mors, bileşen | `tests/*.test.ts` | |
| Rust birim testleri | `src-tauri/src/**` içinde `#[cfg(test)]` | ağ gerektirmez; Overpass yanıt ayrıştırma, hash, FTS, kasa şifreleme… |

Arka uç gerektiren akışlar (indirme, harita çıkarma) tarayıcı önizlemesinde çalışmaz; `npm run tauri dev` ile deneyin.

## Sürüm çıkarma

1. Sürüm numarasını üç dosyada güncelleyin: `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`.
2. `CHANGELOG.md`'ye yazın.
3. `npm run check && npm test && (cd src-tauri && cargo test --lib)`
4. `npm run release` — önce `release/` ve `src-tauri/target/release/bundle/` içindeki eski sürümleri siler, sonra derler ve yalnızca yeni
   yükleyiciyi (`EG AFET_<sürüm>_x64-setup.exe`) SHA-256 değeriyle birlikte `release/` klasörüne koyar.
5. Git etiketi `v<sürüm>` gönderildiğinde CI üç platform için yükleyici üretir.
6. GitHub sürümündeki dosya adları sabittir (`EG-AFET-Windows-x64-Setup.exe`, `EG-AFET-Linux-x64.AppImage`, `EG-AFET-Linux-x64.deb`, `EG-AFET-macOS-Universal.dmg`);
   README bağlantıları `releases/latest/download/…` olduğundan sürüm değişince README güncellenmez. Yeni sürümde her platformun dosyası bulunmalıdır.

## Bilinen dış hizmet davranışları

- **Overpass API:** yoğunlukta 200 kodlu HTML, 429/504 veya yarıda kesilen JSON döner; bağlantıyı sıfırlayabilir. İstemci bunu ele alır (bkz. DECISIONS K7).
- **GitHub API:** kimliksiz istek sınırı saatte 60. Sürüm bilgisi gereken yerlerde tek istek yapılır.
- **Protomaps günlük yapıları:** dosya adı tarihlidir; en yeni yapı `maps.rs` içinde aranır, bulunamazsa önceki günler denenir.
- **AFAD sitesi:** otomatik erişime kapalı; GitHub aynası kullanılır.
- **llama.cpp sürümleri:** hepsi "prerelease" işaretli; `releases/latest` işe yaramaz, liste uç noktası kullanılır.
- **Hugging Face:** indirmeler `huggingface.co/…/resolve/main/…` → CDN yönlendirmesi; erişim onaylı (gated) depolar uygulamadan indirilemez.
