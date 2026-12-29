# EG AFET – Mimari

## Genel görünüm

```
┌──────────────────────────── Svelte 5 arayüz (src/) ────────────────────────────┐
│ App.svelte → TopBar / Sidebar / sayfa (pages, routes) / Toaster                │
│ stores: app (bölüm, sayfa, görevler) · packages (katalog) · settings · toast    │
│ api.ts: call() = Tauri invoke, on() = olay dinleme                              │
└───────────────▲──────────────────────────────────────────────▲─────────────────┘
                │ invoke (komutlar)                             │ olaylar
┌───────────────┴──────────── Rust çekirdek (src-tauri/src/) ───┴─────────────────┐
│ lib.rs (komutlar) · tasks.rs (görev kuyruğu) · download.rs (Range, hash)        │
│ packages.rs (katalog, kurulum) · maps.rs (egmap protokolü, go-pmtiles)          │
│ kiwix.rs (OPDS, kiwix-serve) · library.rs (FTS5) · turkiye.rs (AFAD/OSM/deprem) │
│ llm.rs (llama.cpp motoru, modeller, sohbet) · ai.rs (RAG kaynakları)            │
│ vault.rs (AES-256-GCM + Argon2id) · net.rs (izin listesi)                        │
│ db.rs (SQLite şema) · config.rs (veri klasörü) · places.rs · hardware.rs        │
└──────────────────────────────────────────────────────────────────────────────────┘
        │ yerel dosyalar: EG_AFET_Veri/{zim,maps,ai_models,turkiye,library_tr,documents,cache,db}
        │ yardımcı süreçler: kiwix-serve (127.0.0.1), go-pmtiles, llama-server (127.0.0.1, rastgele port)
```

## Bölümler ve sayfalar

- İki bölüm: **Dünya** (`dunya`) ve **Türkiye** (`turkiye`). Her bölümün kendi durumu vardır
  (`app.sections[bölüm]`: açık sayfa, harita konumu, kütüphane sekmeleri, sohbet geçmişi…).
- Sayfa seçimi `go(page)` ile; yönlendirici yoktur (`App.svelte` içinde `{#if page === …}`).
- Harita sayfası tembel yüklenir (`import('$lib/pages/MapPage.svelte')`), ana paket küçük kalır.

| Sayfa | Dosya | İlgili paketler (DownloadPanel) |
|---|---|---|
| Pano | `routes/*/Dashboard.svelte` + `components/DashboardCore.svelte` | Temel profil (tek tık) |
| Kütüphane | `pages/Library.svelte` | `tool-kiwix`, `zim-*` |
| Harita | `pages/MapPage.svelte` | `map-*` + il haritası (`ProvinceMapDownloader`) |
| Yapay Zekâ | `pages/Assistant.svelte` → `ai/AiChat.svelte`, `ai/AiModels.svelte` | motor + GGUF modeller (kendi akışı, `stores/ai.svelte.ts`) |
| Toplanma Alanları | `routes/turkiye/Assembly.svelte` | `data-assembly-afad`, `data-assembly-osm` |
| Sağlık Noktaları | `routes/turkiye/Health.svelte` | `data-health`, `data-shelters` |
| Depremler ve Faylar | `routes/turkiye/Quakes.svelte` | `data-faults` (+ canlı yenileme) |
| Paket Yöneticisi | `pages/Packages.svelte` | tüm katalog |

## Ortak arayüz bileşenleri

| Bileşen | Görev |
|---|---|
| `PackageList` | Paketleri durumlarıyla listeler: kurulu / indiriliyor (ilerleme, duraklat, sürdür, iptal) / hata (neden + yeniden dene) / İndir. Kurulu olanlar üstte. |
| `DownloadPanel` | Sayfa içi indirme: verilen `ids` için `PackageList` + "Tümünü indir". |
| `ProvinceMapDownloader` | Aranabilir il seçimi, 3 ayrıntı düzeyi (z12/z14/z15) açıklama ve tahmini boyutla, durum aynı kartta. |
| `Combobox` | Yazarak aranabilen seçim kutusu (Türkçe katlama `foldTr`), klavye ile gezinme, `aria-combobox`. |
| `Toaster` + `toast` | Ekranın sağ altında bildirimler; hatalar kapatılana kadar (≤20 sn) kalır. |
| `Segmented`, `Notice`, `Empty`, `Progress`, `PageHeader` | Temel yapı taşları. |

`stores/packages.svelte.ts`: `catalogOf(section)` (katalog + kurulu liste, `installed-changed` olayıyla yenilenir),
`taskFor(id)`, `installPackages(ids)`, `removePackage(id)`, `taskControl(id, action)`.

## Görev sistemi (`tasks.rs`)

```
TaskSpec { id, label, section, package_id, job, then: [PostAction] }
Job:        Http{url,dest,sha256,md5,size} | Extract{source,dest,bbox,maxzoom} | Import{what,arg} | Copy{src,dest,sha256} (Ollama blob aktarma)
PostAction: Register{kind,title,version,meta} | InstallKiwixTools | InstallPmtilesTool | InstallLlamaEngine{version} | IndexLibrary{…}
Durumlar:   queued → running → (verifying) → done | paused | error | canceled
```

- Görevler `tasks` tablosuna yazılır; uygulama yeniden açıldığında yarım kalanlar "duraklatıldı" olarak döner.
  Artık desteklenmeyen iş türündeki kayıtlar (ör. 1.2 ve öncesinin Ollama indirmeleri) açılışta silinir.
- Eşzamanlılık sınırı `config.max_concurrent` (1–8). `tool-*` paketleri sınırdan muaftır.
- HTTP indirmeleri `.part` dosyasına yazılır, `Range` ile sürer, sunucu Range'i yok sayarsa baştan başlar,
  416 yanıtı "tamamlandı" sayılır; ardından hash doğrulanır.
- Her durum değişikliğinde `task` olayı yayınlanır; arayüz `app.tasks` dizisini günceller.
- Kurulum bitince `installed` tablosuna yazılır ve `installed-changed` olayı yayınlanır.

## Türkiye verileri (`turkiye.rs`)

| `Import.what` | Kaynak | Not |
|---|---|---|
| `assembly_afad` | GitHub: RKursatV/afad-toplanma-alani-acik-veri | dosya başına 3 deneme; il/ilçe/mahalle alanın kendi kaydından okunur, kimliğe göre tekilleştirilir (K4) |
| `assembly_osm`, `health`, `shelters` | Overpass API (3 ayna) | il il; kaldığı yerden devam; başarısız iller listelenir |
| `places` | Overpass | yer adı araması (FTS) için |
| `faults` | GEM Global Active Faults | Türkiye kutusuna kırpılır |
| `quakes` | Kandilli, AFAD, EMSC, USGS | önbellekli; biri çökerse diğerleri |

Overpass yanıtları 200 kodlu HTML hata sayfası, yarım JSON veya `remark: runtime error` içerebilir;
`parse_overpass` bunları ayırt eder, `overpass()` 0/20/60/120 sn beklemeli turlarla tüm aynaları dener.

## Harita (`maps.rs`, `MapPage.svelte`)

- `.pmtiles` dosyaları `egmap://` özel protokolüyle (Windows'ta `http://egmap.localhost/`) Range destekli sunulur.
- Bölge çıkarma: `go-pmtiles extract <kaynak> --bbox --maxzoom`; kaynak Protomaps günlük derlemesi veya kullanıcı aynası.
- Stil: `@protomaps/basemaps` + gömülü glifler (`public/map/fonts`) ve simgeler (`public/map/sprites`).
- Katmanlar: toplanma, sağlık, barınma, fay, deprem, işaretler, konumum; yakınlaştırmaya göre `assembly_bbox` / `poi_search`.

## Veritabanı (`db.rs`)

`kv`, `lib_docs`, `lib_pages`, `lib_fts`(FTS5), `places`, `places_fts`, `assembly`, `pois`, `quakes`, `faults`,
`markers`, `installed`, `bookmarks`, `tasks`, (+ risk, contacts). Türkçe arama için `textnorm::fold`
(ı/i, ş/s, ğ/g, ü/u, ö/o, ç/c, şapkalı harfler) hem yazarken hem ararken uygulanır; arayüzde eşdeğeri `foldTr`.

## Yer imleri

`bookmarks(book, path, title)`: ZIM sayfaları için `book` = kitap kimliği, `path` = makale yolu;
afet kütüphanesi belgeleri için `book = 'lib'`, `path = '<docId>:<sayfa>'`. Okuyucudaki düğme ekle/kaldır arasında geçiş yapar.

## Olaylar (Rust → arayüz)

`task`, `installed-changed`, `datadir-move`, yapay zekâ: `ai-stage {id, stage, secs?}` (sources → loading → waiting → thinking → writing → done),
`ai-token {id, token}`, `ai-reasoning {id, token}`, `ai-sources {id, sources}`, `ai-unloaded`.

## Pencere

`decorations: false`: sistem başlık çubuğu yoktur; `TopBar.svelte` şeridi `data-tauri-drag-region` ile sürüklenir,
küçült / büyüt / kapat düğmeleri sağdadır (`core:window:allow-*` izinleri). Çift tıklama büyütür/küçültür.

## Yapay zekâ (`llm.rs`)

- **Motor:** llama.cpp `llama-server`, GitHub `ggml-org/llama.cpp` sürümlerinden indirilir (Windows x64: Vulkan yapısı — NVIDIA/AMD/Intel
  ekran kartlarında çalışır, yoksa CPU'ya düşer). `cache/bin/llama/` altına açılır, `VERSION` dosyası sürümü tutar.
  Sürümler "prerelease" işaretli olduğundan `/releases?per_page=15` listesinden dosya son ekiyle seçilir; SHA-256 `digest` alanından.
- **Modeller:** `ai_models/gguf/*.gguf` + yan dosya `<dosya>.json` (başlık, depo, lisans). Hugging Face API ile arama (`filter=gguf`),
  depo ağacından tek dosyalı GGUF'lar listelenir (mmproj/imatrix vb. yardımcı dosyalar ve parçalı modeller elenir, erişim onaylı depolar reddedilir);
  her dosya HF'nin `lfs.oid` SHA-256'sı ile doğrulanır. Önerilen katalog ve donanıma göre öneri `hardware.rs`'tedir.
- **Ollama'dan aktarma:** Ollama blob'ları zaten GGUF'tur; `manifests/…` okunup blob doğrulanarak kopyalanır (`Job::Copy`).
- **Sunucu:** ilk soruda seçili modelle başlatılır (`-c ai_ctx`, GPU kapalıysa `-ngl 0`), `/health` 200 olana kadar
  "Model belleğe yükleniyor… N sn" aşaması yayınlanır; çıktı `cache/llama-server.log`. Kullanılan aygıt ve GPU'daki katman sayısı günlükten okunur.
  20 dk boşta kalınca kapanır (`ai-unloaded`); pencere kapanınca öldürülür.
- **Sohbet:** `/v1/chat/completions` akışı. İki kip: **genel** (modelin kendi bilgisi) ve **verilerimle** (`ai::gather_sources` → numaralı
  kaynaklarla istem; bilgi yoksa model bunu söyleyip "Genel bilgi (kaynaksız)" başlığıyla cevaplar). Selamlaşma gibi kısa mesajlarda kaynak aranmaz.
  `<think>` blokları ve `reasoning_content` ayrı "Düşünme" alanına gider. Sohbetler arayüzde `kv` deposunda saklanır (en çok 50).
