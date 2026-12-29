# EG AFET

**Acil durumlar için bilgiyi önceden indirin; internet ve elektrik kesildiğinde bile erişin.**

EG AFET; çevrimdışı kütüphane (Wikipedia ve diğer ZIM içerikleri), çevrimdışı harita, Türkiye'ye özel afet verileri (toplanma alanları, sağlık noktaları, depremler, aktif faylar), yerel yapay zekâ asistanı, şifreli belge kasası ve acil durum araçlarını tek bir masaüstü uygulamasında toplar. Windows, Linux ve macOS'ta çalışır.

> EG AFET resmi uyarı ve kurtarma hizmetlerinin yerine geçmez. Acil durumda önce **112**'yi arayın.

English: [README.en.md](README.en.md)

## İndir ve kur (Windows)

### [⬇ EG AFET 1.4.1 kurulum dosyasını indir (.exe)](https://github.com/ErdemGns/EG-afet/releases/download/v1.4.1/EG.AFET_1.4.1_x64-setup.exe)

Windows 10/11 (64 bit) · yaklaşık 6 MB · ücretsiz · yönetici izni gerekmez · [tüm sürümler](https://github.com/ErdemGns/EG-afet/releases)

1. Yukarıdaki bağlantıdan **`EG.AFET_1.4.1_x64-setup.exe`** dosyasını indirin.
2. İndirilen dosyaya çift tıklayın.
3. Windows "Kişisel bilgisayarınızı korudu" uyarısını gösterirse **Ek bilgi → Yine de çalıştır** seçin.
   Yükleyici dijital olarak imzalanmadığı için bu uyarı çıkabilir; dosyayı yalnızca bu sayfadan indirin.
4. Dili (Türkçe/İngilizce) seçip kurulum adımlarını tamamlayın ve **EG AFET**'i Başlat menüsünden açın.
5. İlk açılışta veri klasörünü seçin (USB bellek veya harici disk olabilir).
6. İnternet varken **İndirme ve Paket Yöneticisi → Temel** profilini indirin. İndirilen içerik bundan sonra çevrimdışı çalışır.

<details>
<summary>İndirilen dosyayı doğrulama (isteğe bağlı)</summary>

PowerShell'de aşağıdaki komutu çalıştırın; çıkan değer [sürüm sayfasındaki](https://github.com/ErdemGns/EG-afet/releases/tag/v1.4.1) SHA-256 değeriyle aynı olmalıdır:

```powershell
Get-FileHash "$env:USERPROFILE\Downloads\EG.AFET_1.4.1_x64-setup.exe" -Algorithm SHA256
```

</details>

## Özellikler

| Bölüm | Ne yapar |
|---|---|
| **Pano** | Kurulu paketler, disk, son güncelleme, bağlantı durumu, hazırlık skoru, hızlı kartlar (en yakın toplanma alanı, 112, rehber, depremler, fener) |
| **Kütüphane** | Kiwix OPDS kataloğundan ZIM indirme, çoklu sekmeli okuyucu, yer imleri, PDF'e yazdırma; Türkçe karakter duyarlı (ı/i, ş/s…) tam metin aramalı afet kütüphanesi (PDF/TXT/MD içe aktarma) |
| **Harita** | MapLibre + PMTiles, yerel `egmap://` protokolüyle çevrimdışı; dünya/Türkiye/il haritaları, katmanlar (toplanma, hastane, eczane, kan merkezi, barınma, fay, deprem, kayıtlı yerler), elle konum, ev/iş/okul, yer arama (FTS), haversine mesafe ve yön |
| **Yapay Zekâ** | Donanım tarama, gerekçeli model önerisi, uygulamanın içinde çalışan llama.cpp motoru (ayrı program yok), Hugging Face'ten GGUF model indirme ve arama, genel sohbet + kaynak gösteren "verilerimle" kipi (rehber, kütüphane, ZIM, isteğe bağlı kasa), kayıtlı sohbetler |
| **Acil Durum Araçları** | Çanta listesi (AFAD), aile planı kartı (yazdırılabilir), su/gıda hesabı, ilk yardım hızlı rehberi, acil numaralar, fener/SOS/Mors ışığı, Mors çevirici, “Güvendeyim” mesajı, telsiz/Meshtastic rehberi, birim dönüştürücü, gün doğumu/batımı, güç bütçesi, zamanlayıcı + notlar |
| **Türkiye** | Toplanma alanları (il → ilçe → mahalle, elle ekleme), sağlık noktaları ve geçici barınma, il acil iletişim, depremler (Kandilli/AFAD/EMSC/USGS, önbellekli), aktif faylar (GEM), mahalle risk verisi içe aktarma, hayatta kalma rehberi |
| **Belge Kasası** | AES-256-GCM + Argon2id, otomatik kilit, isteğe bağlı yapay zekâ erişimi |
| **Paket Yöneticisi** | Dünya/Türkiye katalogları, Temel/Standart/Tam profiller, disk hesabı, duraklat/sürdür, HTTP Range ile kaldığı yerden devam, SHA-256 doğrulama, eşzamanlılık sınırı, güncelleme denetimi |

## Gizlilik ve güvenlik

- Hesap, telemetri, reklam yok. Uygulama kendiliğinden internete bağlanmaz.
- İnternet yalnızca kullanıcının başlattığı indirme/güncelleme işlemlerinde, **izin listesindeki** resmi alan adlarına (Kiwix, Protomaps, GitHub sürümleri, AFAD, Kandilli, EMSC, USGS, Overpass…) kullanılır. Yönlendirmeler yalnızca HTTPS ve izin listesi içinde takip edilir.
- Her indirilen dosya SHA-256 (veya kaynağın sunduğu MD5) ile doğrulanır; doğrulanmayan dosya kurulmaz.
- Yapay zekâ motoru (llama.cpp) resmi GitHub sürümünden indirilir, GitHub dosya özetiyle (SHA-256) doğrulanır ve yalnızca 127.0.0.1 üzerinde çalışır. Modeller Hugging Face'ten indirilir ve her dosya Hugging Face'in bildirdiği SHA-256 ile doğrulanır.
- Tauri yetenekleri (capabilities) en az yetki ilkesiyle tanımlıdır; CSP yalnızca yerel kaynaklara izin verir.

## Kurulum ayrıntıları

- **Windows:** hazır yükleyici yayımlanır; adımlar için [İndir ve kur](#indir-ve-kur-windows) bölümüne bakın.
  Kurulum yalnızca geçerli kullanıcı içindir. Bilgisayarda Microsoft Edge WebView2 yoksa (Windows 11'de hazır gelir) yükleyici onu internetten indirir.
- **Linux ve macOS:** hazır paket henüz yayımlanmadı; [kaynaktan derleyebilirsiniz](#üç-platform-için-derleme).

İlk açılışta veri klasörünü seçin (USB bellek/harici disk olabilir). Uygulama şu yapıyı oluşturur:

```
EG_AFET_Veri/
├── zim/          ZIM içerikleri
├── maps/         .pmtiles haritalar
├── ai_models/gguf/  Yapay zekâ modelleri (GGUF)
├── turkiye/      Türkiye ham veri dosyaları
├── library_tr/   Türkçe afet kütüphanesi belgeleri
├── documents/    Belge Kasası (şifreli)
├── cache/        geçici indirmeler, araçlar (kiwix-serve, go-pmtiles)
└── db/           SQLite veritabanı (FTS5)
```

Ardından **İndirme ve Paket Yöneticisi → Temel** profilini seçmeniz yeterlidir.

## Geliştirme

Gereksinimler: Node.js 20+, Rust (stable), platform bağımlılıkları ([Tauri önkoşulları](https://tauri.app/start/prerequisites/)).

```bash
npm ci
npm run tauri dev        # geliştirme modunda uygulama
npm run check            # svelte-check (TypeScript)
npm test                 # Vitest (i18n eşleşmesi, tema karşıtlığı, geo/Mors, bileşen testleri)
cd src-tauri && cargo test --lib   # Rust testleri (indirme sürdürme, hash, Türkçe arama…)
```

### Üç platform için derleme

```bash
# Windows (NSIS kurulum dosyası)
npm run tauri build

# Linux (AppImage + deb) — Ubuntu 22.04+
sudo apt install libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf
npm run tauri build

# macOS universal (Apple Silicon + Intel)
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run tauri build -- --target universal-apple-darwin
```

Çıktılar `src-tauri/target/release/bundle/` (macOS'ta `target/universal-apple-darwin/release/bundle/`) altındadır. `v*` etiketi gönderildiğinde `.github/workflows/release.yml` üç platformu otomatik derleyip taslak bir GitHub Release oluşturur.

### Proje yapısı

```
EG AFET/
├── src-tauri/          Rust çekirdek (indirme, doğrulama, SQLite/FTS5, harita protokolü, kiwix-serve, llama.cpp, kasa)
├── src/
│   ├── routes/dunya    Dünya panosu
│   ├── routes/turkiye  Türkiye panosu, toplanma alanları, sağlık, depremler
│   └── lib/            components, pages, stores, i18n (tr.json, en.json), themes, data
├── catalog/            world.json, turkiye.json, provinces.json, world_places.json
├── content/            tr/ ve en/ gömülü hayatta kalma rehberi (Markdown)
├── public/map/         çevrimdışı harita glifleri ve simgeleri
├── scripts/            Türkiye veri paketi hazırlayıcı (Python → SQLite)
└── tests/              Vitest testleri
```

## Türkiye veri hazırlığı

Uygulama Türkiye verilerini Paket Yöneticisi üzerinden doğrudan kaynaklarından indirir. İnternet olmayan bilgisayarlara hazır veri taşımak için tek bir SQLite paketi üretilebilir:

```bash
python scripts/build_turkiye_pack.py --out turkiye_pack.sqlite             # 81 il, tüm veriler (uzun sürer)
python scripts/build_turkiye_pack.py --only afad,faults                     # yalnızca AFAD + faylar
python scripts/build_turkiye_pack.py --only health --provinces 06,34,35     # seçili iller
```

Oluşan dosya uygulamada **İndirme ve Paket Yöneticisi → Veri paketi (SQLite) içe aktar** ile yüklenir. Betik yalnızca Python standart kütüphanesini kullanır.

## Veri kaynakları ve bilinen sınırlamalar

| Veri | Kaynak | Not |
|---|---|---|
| ZIM içerikleri | `opds.library.kiwix.org` (OPDS v2) | `library.kiwix.org` artık bu adrese yönlendiriyor. wikiHow ZIM'i katalogda bulunmadığından listeye alınmadı. |
| ZIM okuyucu | `download.kiwix.org/release/kiwix-tools/` | GPL-3.0 olduğu için gömülmez; ilk kullanımda indirilir, MD5 ile doğrulanır. |
| Harita | Protomaps günlük yapıları (`build.protomaps.com`) + `go-pmtiles extract` | Ülke/il bölgesi HTTP Range ile çıkarılır. Kendi aynanızı veya yerel `.pmtiles` dosyanızı Ayarlar'dan ekleyebilirsiniz (HAS_Disk benzeri kurulumlar). |
| Toplanma alanları | AFAD/e-Devlet açık veri aynası (RKursatV) — deprem bölgesindeki 10 il | AFAD sitesi otomatik erişime kapalıdır; diğer iller için OpenStreetMap `emergency=assembly_point` kullanılır. CSV/GeoJSON içe aktarma ve elle ekleme mümkündür. |
| Sağlık noktaları | OpenStreetMap (HOT/HDX haftalık dışa aktarımları; yedek: Overpass) | Sağlık Bakanlığı listeleri için CSV içe aktarıcı vardır. Nöbetçi eczane bilgisi günlük değiştiğinden sunulmaz (uyarı gösterilir). |
| Depremler | Kandilli `lst0.asp`, AFAD `apiv2`, EMSC FDSN, USGS GeoJSON | Önbelleğe alınır, “güncelleme zamanı” gösterilir. AFAD API'si boş dönerse diğer kaynaklar kullanılır. |
| Aktif faylar | GEM Global Active Faults (CC BY-SA 4.0) | MTA Diri Fay Haritası'nın yeniden dağıtım lisansı açık olmadığı için kullanılmaz. |
| İl haritası sınırları | geoBoundaries gbOpen TUR ADM1 (CC BY-SA) | 81 ilin sınır kutusu `catalog/provinces.json`, sadeleştirilmiş sınırları `catalog/province_shapes.json` içine gömülüdür (noktanın ilini bulmak için). |
| Türkçe afet kütüphanesi | Gömülü rehber + kullanıcı içe aktarması + izin listesindeki resmi alan adlarından (AFAD, Kızılay, Sağlık Bakanlığı) bağlantıyla indirme | AFAD yayın sayfası PDF bağlantılarını otomatik erişime açmadığı için toplu indirme yapılmaz. |
| Mahalle risk verisi | Belediyelerin açık veri portalları (CSV) | Ulusal açık veri olmadığından içe aktarma ile çalışır. |

Ayrıntılı lisans listesi: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Lisans

MIT — bkz. [LICENSE](LICENSE). EG AFET bir **EG ARGE MÜHENDİSLİK** ürünüdür.

Katkıda bulunanlar: Harita Mühendisi Erdem GÜNEŞ (erdem.gunes@muhendis.me), Bilgisayar Mühendisi Ersin GÜNEŞ (ersin.gunes@muhendis.me) — [muhendis.me](https://muhendis.me)
