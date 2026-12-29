# EG AFET – Geliştirici ve yapay zekâ ajanı rehberi

Bu dosya projede çalışan herkes (insan geliştirici, Claude Code, Codex vb.) için **tek doğruluk kaynağıdır**.
Ayrıntılar: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) · Kararlar: [docs/DECISIONS.md](docs/DECISIONS.md) · Geliştirme akışı: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) · Sürümler: [CHANGELOG.md](CHANGELOG.md)

## Proje özeti

EG AFET; internet ve elektrik kesildiğinde bile çalışan, **çevrimdışı** bir acil durum masaüstü uygulamasıdır
(Windows / Linux / macOS). Kütüphane (ZIM + Türkçe afet kütüphanesi), çevrimdışı harita, Türkiye afet verileri,
uygulamaya gömülü yerel yapay zekâ (llama.cpp, genel sohbet + verilere dayalı kip), şifreli belge kasası, acil durum araçları ve paket yöneticisi içerir.
Arayüz dili Türkçe/İngilizce; birincil kullanıcı Türkiye'dedir.

**Yığın:** Tauri 2 (Rust) · Svelte 5 (runes) + TypeScript · Vite · Tailwind CSS v4 · MapLibre GL 6 + PMTiles · SQLite (FTS5) · kiwix-serve · llama.cpp (llama-server).

## Komutlar (proje kökünde çalıştırılır)

| İş | Komut |
|---|---|
| Bağımlılıklar | `npm ci` |
| Geliştirme (uygulama) | `npm run tauri dev` |
| Yalnızca arayüz (tarayıcı, arka uçsuz) | `npm run dev` → http://localhost:1420 |
| Tür denetimi | `npm run check` (0 hata, 0 uyarı olmalı) |
| Arayüz testleri | `npm test` (Vitest) |
| Rust testleri | `cd src-tauri && cargo test --lib` |
| Yükleyici derleme | `npm run release` (eski sürümleri temizler → derler → `release/`) |
| Çeviri dosyaları | `python scripts/i18n_gen.py src/lib/i18n` |
| Türkiye veri paketi | `python scripts/build_turkiye_pack.py --help` |

Windows'ta Rust araçları PATH'te değilse: `export PATH="$HOME/.cargo/bin:$PATH"` (Git Bash).

## Değişmez kurallar

1. **Çevrimdışı önce gelir.** Uygulama kendiliğinden internete çıkmaz; yalnızca kullanıcının başlattığı indirmeler.
   Yeni bir alan adı gerekiyorsa `src-tauri/src/net.rs` → `ALLOWED_HOSTS` listesine ekleyin ve gerekçesini yazın.
2. **İndirilen her dosya doğrulanır** (SHA-256 / MD5). Doğrulanamayan dosya kurulmaz. GitHub sürümlerinde
   `download::github_asset_sha256` (API `digest` alanı) kullanılır.
3. **Telemetri, hesap, reklam yok.** Kişisel veri dışarı gönderilmez.
4. **Arayüzdeki her metin i18n'den gelir.** `src/lib/i18n/tr.json` ve `en.json` elle düzenlenmez;
   `scripts/i18n_gen.py` içine `add('bolum', {'anahtar': ('Türkçe', 'English')})` eklenip üretici çalıştırılır.
   `tests/i18n.test.ts` iki dilin eşleşmesini ve koddaki her `t('…')` anahtarının tanımlı olmasını denetler.
5. **Hiçbir işlem sessiz kalmaz.** Kullanıcı eylemlerinin sonucu `toast.ok/info/warn/error`
   (`$lib/stores/toast.svelte`) ile gösterilir. Sayfa başına sabit hata kutusu yerine bildirim kullanın.
6. **Veri, ihtiyaç duyulan sayfada indirilebilir.** Boş durumlarda Paket Yöneticisi'ne yönlendirmek yerine
   `<DownloadPanel ids={[...]} />` kullanın. Paket kimlikleri `catalog/*.json` içindedir.
7. **İndirilen içerik önce gelir.** Listelerde kurulu öğeler üstte; Kütüphane ilk sekmesi "İndirilen içerikler".
8. **Uzun seçim listeleri yazarak aranabilir olmalı:** `<Combobox>` (Türkçe karakter duyarsız) kullanın; 81 il için `<select>` kullanmayın.
9. **Butonlar:** `.btn` (40 px), `.btn-sm` (36 px), simge butonu `.btn-icon` (36×36) + `aria-label` ve `title`.
   `!p-1`, `!py-1 text-xs` gibi küçültmeler kullanmayın.
10. **Lisanslar:** GPL bileşenler (kiwix-tools) gömülmez, ilk kullanımda indirilir. Yeni veri kaynağı eklerken
    `THIRD_PARTY_NOTICES.md` ve README "Veri kaynakları" tablosunu güncelleyin. Lisansı belirsiz veri (ör. MTA) eklenmez.
11. Kodda `TODO`/yer tutucu bırakılmaz; erişilemeyen kaynak için çalışan bir yedek ve açıklama yazılır.

## Svelte 5 tuzakları (bu projede yaşandı)

- `$derived` içinde `$state` değiştirmek hata verir (`state_unsafe_mutation`). Yan etkili yüklemeleri
  `queueMicrotask` ile erteleyin (bkz. `stores/packages.svelte.ts → catalogOf`) ya da `$effect` kullanın.
- `lucide-svelte` simgeleri Svelte 4 sınıf bileşenidir: prop tipi `any` olmalı (`Component<...>` değil).
- `maplibre-gl` varsayılan dışa aktarım içermez: `import * as maplibregl from 'maplibre-gl'`.
  Worker adresi açıkça verilmelidir: `maplibregl.setWorkerUrl(workerUrl)` (`?url` içe aktarımı, MapPage.svelte).
- **Üçüncü taraf CSS katmansızdır ve Tailwind sınıflarını ezer** (Tailwind v4 yardımcıları `@layer` içinde).
  Örnek: `.maplibregl-map { position: relative }` harita kutusunun `absolute inset-0` sınıfını ezip yüksekliği 0 yapıyordu.
  Kütüphanelerin sınıf eklediği öğelere konum/boyutu satır içi `style` ile verin.
- Tauri komut argümanları JS tarafında camelCase'dir (`docId`, `minMag`), Rust'ta snake_case.
- `async` fonksiyonu `$effect` içinde çağırırken yalnızca ilk `await`'e kadar okunan durumlar izlenir.

## Rust tarafı notları

- Uzun işler `tasks.rs` görev kuyruğundan geçer (`Job::Http | Extract | Import | Copy` + `PostAction`).
  Görevler duraklatılabilir/sürdürülebilir; hata durumundaki görev ▶ ile yeniden denenir (`resume`).
- `tool-*` paketleri (kiwix-serve, go-pmtiles) eşzamanlılık sınırına takılmaz; harita çıkarma, araç kurulumu bitene kadar bekler.
- İl il çalışan OSM içe aktarmaları tamamlanan illeri `kv` tablosunda `progress:<iş>:<arg>` anahtarıyla saklar;
  yeniden başlatınca yalnızca kalan iller indirilir. Paket kaldırılınca bu kayıtlar silinir.
- **OSM verileri önce HOT/HDX hazır dosyalarından** (`turkiye.rs → import_hdx`, `production-raw-data-api.s3.amazonaws.com`, haftalık GeoJSON zip;
  il kodu `adm1_pcode`). Overpass yalnızca yedek ve toplanma noktaları içindir. 12/2026 itibarıyla overpass-api.de bu IP'yi kalıcı engelliyor,
  kumi/private.coffee bozuk; çalışan: maps.mail.ru (ağ geçidi ~38 sn'de 504 verir; `area` sorguları yerine sınır kutusu kullanın).
- Noktanın ilini bulmak için `places::province_code_at` (gömülü `catalog/province_shapes.json`, `scripts/build_province_shapes.py`).
- Görevler `tasks::run` içinde durdurma bayrağıyla `select!` edilir; duraklat/iptal anında etkili olur.
- Overpass çağrıları `turkiye.rs → overpass()` üzerinden: yanıt metin olarak okunur, `parse_overpass` doğrular,
  aynalar arasında artan beklemeyle yeniden dener ve durdurma isteğini her saniye kontrol eder.
- **Kiwix kataloğu** 12/2026 itibarıyla `.zim.meta4` yerine doğrudan `.zim` adresi veriyor; boyut ve özet için adres her zaman
  `kiwix::zim_and_meta4_url` ile üretilir (iki biçim de kabul edilir).
- **kiwix-serve (Windows)** "/" içeren veya ASCII dışı karakterli mutlak yolları açamaz ("Unable to add the ZIM file").
  `kiwix::zim_arg` ZIM klasörüne geçip yalın dosya adı verir. Sunucu olayları `cache/kiwix-serve.log`, çıktısı `cache/kiwix-serve.out`.
- Ağ isteklerinde her zaman `.timeout(...)` kullanın; paylaşılan istemcide yalnızca bağlantı (20 sn) ve boşta okuma (120 sn) zaman aşımı vardır.
- **Yapay zekâ** `llm.rs`: llama-server süreci `AppState.llm` içinde; model değişince/ayar kaydedilince `llm::stop_server`.
  Sohbet aşamaları `ai-stage` olayıyla bildirilir; arayüzde "çalışıyor mu" belirsizliği olmasın diye her yeni bekleme noktası için aşama yayınlayın.
  Motoru gerçek uygulamada denemek GPU/bellek kullanır; otomatik testler `cargo test --lib` (ayrıştırma, isimlendirme) ile sınırlıdır.
- Arka uçtan gelen Türkçe ilerleme/hata metinleri İngilizce arayüzde `bt()` (`src/lib/i18n/backend.ts`) ile çevrilir; yeni mesaja kalıp ekleyin.
- **Ad:** görünen ad "EG AFET"; kimlik `me.muhendis.egacil`, `egacil.kv.` öneki ve `eg-acil-turkiye-pack/1` biçim adı uyumluluk için değişmez.
- İl sınır kutuları `catalog/provinces.json` içinde gömülüdür (`bbox`, `area_km2`); il haritası için ağ gerekmez.

## Bir değişikliği bitirmeden önce

1. `npm run check` → 0 hata/uyarı
2. `npm test` ve `cd src-tauri && cargo test --lib` → hepsi geçmeli
3. Gerçek uygulamada doğrulama: `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9333` ile `src-tauri/target/release/eg-afet.exe`'yi açıp
   `http://127.0.0.1:9333/json` üzerinden (CDP) `window.__TAURI_INTERNALS__.invoke(...)` çağırabilir, ekran görüntüsü alabilirsiniz.
   Görsel değişiklikte `npm run dev` ile sayfayı açıp kontrol edin (arka uç olmadan işlemler "yalnızca masaüstü uygulamasında çalışır" bildirimi verir; normaldir)
4. Yeni metinler için i18n üreticisini çalıştırın
5. Kullanıcıya görünen değişiklikleri `CHANGELOG.md`'ye yazın; sürüm numarası `package.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` üçünde aynı olmalı
