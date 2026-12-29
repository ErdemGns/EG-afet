<div align="center">

<img src="docs/gorseller/afis.png" alt="EG AFET – internet ve elektrik kesildiğinde bile yanınızda" width="100%">

<br><br>

**Türkçe** · [English](README.en.md)

[![Son sürüm](https://img.shields.io/github/v/release/ErdemGns/EG-afet?label=s%C3%BCr%C3%BCm&color=E8901C)](https://github.com/ErdemGns/EG-afet/releases/latest)
[![Lisans: MIT](https://img.shields.io/badge/lisans-MIT-15233A)](LICENSE)
![Ücretsiz](https://img.shields.io/badge/%C3%BCcretsiz-hesap%20gerekmez-2E9E5B)

[**İndir**](#indir) · [**Neler yapar?**](#neler-yapar) · [**Nasıl kullanılır?**](#nasil-kullanilir) · [**Sık sorulanlar**](#sss) · [**Geliştiriciler**](#gelistirici)

</div>

## EG AFET nedir?

Büyük bir depremde ilk kesilen şeyler çoğu zaman **internet, telefon ve elektriktir**. Oysa en çok bilgiye o anda ihtiyaç duyarsınız:
*Toplanma alanı nerede? En yakın hastane hangisi? Kanamayı nasıl durdururum? Suyu nasıl temizlerim?*

**EG AFET, bu bilgileri önceden bilgisayarınıza indirir.** Bağlantı kesildiğinde harita, rehber, kütüphane ve araçlar çalışmaya devam eder.

> [!IMPORTANT]
> EG AFET resmi uyarı ve kurtarma hizmetlerinin yerine geçmez. Acil durumda önce **112**'yi arayın.

<a id="indir"></a>

## ⬇️ İndir

Bilgisayarınıza uygun düğmeye tıklayın; indirme hemen başlar.

<div align="center">

<a href="https://github.com/ErdemGns/EG-afet/releases/latest/download/EG-AFET-Windows-x64-Setup.exe"><img src="docs/gorseller/indir-windows.svg" alt="Windows için indir (.exe)" width="264"></a>
&nbsp;
<a href="https://github.com/ErdemGns/EG-afet/releases/latest/download/EG-AFET-macOS-Universal.dmg"><img src="docs/gorseller/indir-macos.svg" alt="macOS için indir (.dmg)" width="264"></a>
<br><br>
<a href="https://github.com/ErdemGns/EG-afet/releases/latest/download/EG-AFET-Linux-x64.AppImage"><img src="docs/gorseller/indir-linux.svg" alt="Linux için indir (.AppImage)" width="264"></a>
&nbsp;
<a href="https://github.com/ErdemGns/EG-afet/releases/latest/download/EG-AFET-Linux-x64.deb"><img src="docs/gorseller/indir-linux-deb.svg" alt="Ubuntu / Debian için indir (.deb)" width="264"></a>

Ücretsiz · Hesap gerekmez · [Tüm sürümler](https://github.com/ErdemGns/EG-afet/releases)

</div>

### Kurulum

İşletim sisteminize tıklayıp adımları izleyin.

<details open>
<summary><b>🪟 Windows</b> (10 / 11, 64 bit)</summary>

1. İndirdiğiniz **`EG-AFET-Windows-x64-Setup.exe`** dosyasına çift tıklayın.
2. "Windows kişisel bilgisayarınızı korudu" penceresi çıkarsa **Ek bilgi → Yine de çalıştır** seçin.
3. Dili seçip kurulumu tamamlayın. Yönetici şifresi gerekmez.
4. **EG AFET**'i Başlat menüsünden açın.

</details>

<details>
<summary><b>🍎 macOS</b> (Apple Silicon ve Intel)</summary>

1. İndirdiğiniz **`EG-AFET-macOS-Universal.dmg`** dosyasını açın, **EG AFET** simgesini **Applications (Uygulamalar)** klasörüne sürükleyin.
2. Uygulamayı açın. macOS ilk seferde engellerse uyarıyı kapatın.
3. **Sistem Ayarları → Gizlilik ve Güvenlik** sayfasının altındaki **Yine de Aç** düğmesine basıp onaylayın. Bu yalnızca bir kez gerekir.

</details>

<details>
<summary><b>🐧 Linux</b> (64 bit, Ubuntu 22.04 veya daha yeni)</summary>

**Ubuntu / Debian (`.deb`)** – dosyayı indirdiğiniz klasörde:

```bash
sudo apt install ./EG-AFET-Linux-x64.deb
```

**Diğer dağıtımlar (`.AppImage`)** – kurulum gerekmez, çalıştırma izni verip açın:

```bash
chmod +x EG-AFET-Linux-x64.AppImage
./EG-AFET-Linux-x64.AppImage
```

AppImage açılmazsa dağıtımınızın FUSE 2 paketini kurun (Ubuntu 22.04: `libfuse2`, 24.04: `libfuse2t64`).

</details>

> [!NOTE]
> **Güvenlik uyarısı neden çıkıyor?** Yükleyicilerde ücretli bir geliştirici sertifikası yok; Windows ve macOS bu yüzden uyarır.
> Dosyaları yalnızca bu sayfadan indirin. Doğrulamak isterseniz SHA-256 değerleri [sürüm sayfasındadır](https://github.com/ErdemGns/EG-afet/releases/latest).
>
> Linux ve macOS paketleri yenidir: temiz sanal bilgisayarlarda açıldığı denendi, günlük kullanımda ayrıntılı denenmedi. Sorun yaşarsanız [bize bildirin](https://github.com/ErdemGns/EG-afet/issues).

<a id="neler-yapar"></a>

## ✨ Neler yapar?

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/gorseller/harita.png" alt="Çevrimdışı harita ekranı">
<h3>🗺️ Çevrimdışı harita</h3>
Toplanma alanları, hastaneler, eczaneler ve fay hatları tek haritada. Evinizi kaydedin; en yakın noktanın <b>uzaklığını ve yönünü</b> görün.
</td>
<td width="50%" valign="top">
<img src="docs/gorseller/saglik.png" alt="Sağlık noktaları ekranı">
<h3>🏥 Yakınınızdaki yerler</h3>
Size en yakın hastane, eczane, kan merkezi ve toplanma alanlarını sıralar. Listede olmayan toplanma alanını kendiniz ekleyin.
</td>
</tr>
<tr>
<td valign="top">
<img src="docs/gorseller/rehber.png" alt="Hayatta kalma rehberi ekranı">
<h3>📖 Hayatta kalma rehberi</h3>
Deprem anı, ilk yardım, su, ateş, barınak, enkaz altında… <b>Hiçbir şey indirmeden</b>, kurulumdan hemen sonra hazır.
</td>
<td valign="top">
<img src="docs/gorseller/araclar.png" alt="Acil durum araçları ekranı">
<h3>🎒 Acil durum araçları</h3>
Çanta listesi, aile planı, su ve gıda hesabı, SOS ışığı, Mors çevirici, “Güvendeyim” mesajı ve daha fazlası: <b>13 araç</b>.
</td>
</tr>
<tr>
<td valign="top">
<img src="docs/gorseller/depremler.png" alt="Depremler ekranı">
<h3>📈 Son depremler</h3>
Kandilli, AFAD, EMSC ve USGS verileri bir arada. Son liste internetsizken de görünür.
</td>
<td valign="top">
<img src="docs/gorseller/paketler.png" alt="Paket yöneticisi ekranı">
<h3>📦 Kolay indirme</h3>
Hazır profillerden birini seçin, gerisini uygulama yapsın. İndirme yarıda kalırsa <b>kaldığı yerden</b> sürer.
</td>
</tr>
</table>

**Ayrıca:**

- 📚 **Kütüphane:** Vikipedi ve benzeri kaynakları indirip internetsiz okuyun; kendi PDF'lerinizi ekleyip içinde arayın.
- 🤖 **Yapay zekâ:** Kendi bilgisayarınızda çalışır. Model bir kez indirildikten sonra internet istemez; isterseniz indirdiğiniz verilerden kaynak göstererek yanıt verir.
- 🔒 **Belge kasası:** Kimlik, tapu ve sigorta gibi belgelerin kopyalarını şifreli saklayın.

<a id="nasil-kullanilir"></a>

## 🚀 Nasıl kullanılır?

| | Adım | Ne yapacaksınız? |
|:-:|---|---|
| **1** | **Klasör seçin** | İlk açılışta verilerin nereye kaydedileceğini seçin. USB bellek veya harici disk de olur. |
| **2** | **İnternet varken indirin** | **İndirme ve Paket Yöneticisi**'nde **Temel** profilini seçin (yaklaşık 5 GB). Yeriniz azsa yalnızca kendi ilinizin haritasını ve toplanma alanlarını indirin. |
| **3** | **Evinizi kaydedin** | **Harita**'da evinizi, işinizi ve okulu işaretleyin. Kendi toplanma alanınızı e-Devlet'ten öğrenip ekleyin. |
| **4** | **Hazırlığınızı tamamlayın** | **Acil Durum Araçları**'nda çanta listesini işaretleyin, aile planını doldurup yazdırın. |

**Hepsi bu.** Artık internet kesilse de indirdikleriniz elinizin altında. Bilgisayarınızı şarjlı tutmayı ve ayda bir güncelleme denetimi yapmayı unutmayın.

<a id="sss"></a>

## ❓ Sık sorulanlar

<details>
<summary><b>Gerçekten internetsiz çalışıyor mu?</b></summary>

Evet. Rehber ve araçlar kurulumdan hemen sonra; harita, kütüphane ve yapay zekâ ise bir kez indirildikten sonra internetsiz çalışır. Yeni indirme ve deprem listesini yenileme internet ister.

</details>

<details>
<summary><b>Ücretli mi? Üyelik gerekiyor mu?</b></summary>

Hayır. Ücretsiz ve açık kaynaklıdır; hesap, reklam ve abonelik yoktur.

</details>

<details>
<summary><b>Kişisel bilgilerim bir yere gönderiliyor mu?</b></summary>

Hayır. Kaydettiğiniz yerler, belgeler ve sohbetler bilgisayarınızda kalır; kullanım verisi toplanmaz.
İnternet varken uygulama deprem listesini ve küçük veri paketlerini kendiliğinden günceller. Bunu **Ayarlar → Veri ve Depolama** bölümünden kapatabilirsiniz.

</details>

<details>
<summary><b>Ne kadar yer kaplar?</b></summary>

Türkiye için yaklaşık: **Temel 5 GB**, **Standart 35 GB**, **Tam 300 GB'tan fazla**. Paketleri tek tek de seçebilirsiniz.

</details>

<details>
<summary><b>Telefonda çalışır mı?</b></summary>

Hayır; Windows, Linux ve macOS bilgisayarlar içindir.

</details>

<details>
<summary><b>Yeni sürüme nasıl geçerim?</b></summary>

Yeni yükleyiciyi bu sayfadan indirip kurun. Verileriniz ayrı klasörde olduğu için silinmez.

</details>

<details>
<summary><b>Bilgiler ne kadar güncel?</b></summary>

Son indirdiğiniz tarih kadar.

**Toplanma alanı kayıtları eksiktir.** AFAD kaynaklı veri Şubat 2023 tarihlidir; Hatay, Kahramanmaraş, Gaziantep ve Şanlıurfa gibi deprem illerinde yoğunlaşır, Adana için hiç kayıt içermez. Diğer kayıtlar OpenStreetMap'ten gelir; sayıları azdır ve birçok ilde hiç yoktur. Şimdiden kendi mahallenizin toplanma alanını [e-Devlet](https://www.turkiye.gov.tr)'ten öğrenip uygulamaya elle ekleyin.

</details>

<a id="gelistirici"></a>

## 🛠️ Geliştiriciler ve teknik ayrıntılar

Tauri 2 (Rust) · Svelte 5 + TypeScript · MapLibre + PMTiles · SQLite FTS5 · llama.cpp — katkı rehberi: [AGENTS.md](AGENTS.md) · [mimari](docs/ARCHITECTURE.md) · [sürüm notları](CHANGELOG.md)

<details>
<summary><b>Kaynaktan derleme ve proje yapısı</b></summary>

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

</details>

<details>
<summary><b>Veri klasörünün yapısı</b></summary>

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

</details>

<details>
<summary><b>Güvenlik</b></summary>

- İnternet erişimi izin listesindeki alan adlarıyla sınırlıdır (Kiwix, Protomaps, GitHub, Hugging Face, AFAD, Kandilli, EMSC, USGS, OpenStreetMap hizmetleri…). Yönlendirmeler yalnızca HTTPS ve izin listesi içinde takip edilir.
- İndirilen paketler SHA-256 (veya kaynağın sunduğu MD5) ile doğrulanır; doğrulanamayan dosya kurulmaz.
- Yapay zekâ motoru (llama.cpp) yalnızca 127.0.0.1 üzerinde çalışır.
- Belge kasası AES-256-GCM ve Argon2id kullanır; 15 dakika işlem yapılmazsa kilitlenir.

</details>

<details>
<summary><b>Türkiye veri paketi hazırlama</b></summary>

Uygulama Türkiye verilerini Paket Yöneticisi üzerinden doğrudan kaynaklarından indirir. İnternet olmayan bilgisayarlara hazır veri taşımak için tek bir SQLite paketi üretilebilir:

```bash
python scripts/build_turkiye_pack.py --out turkiye_pack.sqlite             # 81 il, tüm veriler (uzun sürer)
python scripts/build_turkiye_pack.py --only afad,faults                     # yalnızca AFAD + faylar
python scripts/build_turkiye_pack.py --only health --provinces 06,34,35     # seçili iller
```

Oluşan dosya uygulamada **İndirme ve Paket Yöneticisi → Veri paketi (SQLite) içe aktar** ile yüklenir. Betik yalnızca Python standart kütüphanesini kullanır.

</details>

<details>
<summary><b>Veri kaynakları ve bilinen sınırlamalar</b></summary>

| Veri | Kaynak | Not |
|---|---|---|
| ZIM içerikleri | `opds.library.kiwix.org` (OPDS v2) | `library.kiwix.org` artık bu adrese yönlendiriyor. wikiHow ZIM'i katalogda bulunmadığından listeye alınmadı. |
| ZIM okuyucu | `download.kiwix.org/release/kiwix-tools/` | GPL-3.0 olduğu için gömülmez; ilk kullanımda indirilir, MD5 ile doğrulanır. |
| Harita | Protomaps günlük yapıları (`build.protomaps.com`) + `go-pmtiles extract` | Ülke/il bölgesi HTTP Range ile çıkarılır. Kendi aynanızı veya yerel `.pmtiles` dosyanızı Ayarlar'dan ekleyebilirsiniz (HAS_Disk benzeri kurulumlar). |
| Toplanma alanları | AFAD/e-Devlet açık veri aynası (RKursatV) — deprem bölgesi, kapsamı kısmi (Adana için kayıt yok) | AFAD sitesi otomatik erişime kapalıdır; diğer iller için OpenStreetMap `emergency=assembly_point` kullanılır. CSV/GeoJSON içe aktarma ve elle ekleme mümkündür. |
| Sağlık noktaları | OpenStreetMap (HOT/HDX haftalık dışa aktarımları; yedek: Overpass) | Sağlık Bakanlığı listeleri için CSV içe aktarıcı vardır. Nöbetçi eczane bilgisi günlük değiştiğinden sunulmaz (uyarı gösterilir). |
| Depremler | Kandilli `lst0.asp`, AFAD `apiv2`, EMSC FDSN, USGS GeoJSON | Önbelleğe alınır, “güncelleme zamanı” gösterilir. AFAD API'si boş dönerse diğer kaynaklar kullanılır. |
| Aktif faylar | GEM Global Active Faults (CC BY-SA 4.0) | MTA Diri Fay Haritası'nın yeniden dağıtım lisansı açık olmadığı için kullanılmaz. |
| İl haritası sınırları | geoBoundaries gbOpen TUR ADM1 (CC BY-SA) | 81 ilin sınır kutusu `catalog/provinces.json`, sadeleştirilmiş sınırları `catalog/province_shapes.json` içine gömülüdür (noktanın ilini bulmak için). |
| Türkçe afet kütüphanesi | Gömülü rehber + kullanıcı içe aktarması + izin listesindeki resmi alan adlarından (AFAD, Kızılay, Sağlık Bakanlığı) bağlantıyla indirme | AFAD yayın sayfası PDF bağlantılarını otomatik erişime açmadığı için toplu indirme yapılmaz. |
| Mahalle risk verisi | Belediyelerin açık veri portalları (CSV) | Ulusal açık veri olmadığından içe aktarma ile çalışır. |

Ayrıntılı lisans listesi: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

</details>

---

<div align="center">

<img src="public/logo.svg" alt="" width="72">

**EG AFET** bir **EG ARGE MÜHENDİSLİK** ürünüdür · [MIT lisansı](LICENSE) · [muhendis.me](https://muhendis.me)

Harita Mühendisi Erdem GÜNEŞ (erdem.gunes@muhendis.me) · Bilgisayar Mühendisi Ersin GÜNEŞ (ersin.gunes@muhendis.me)

</div>
