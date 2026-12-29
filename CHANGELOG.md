# Sürüm notları

## 1.4.2 – 2026-12-29

### Düzeltmeler
- **AFAD toplanma alanları artık doğru ilde listeleniyor.** Alanlar, bulundukları il yerine kaynaktaki sorgu başlığının iliyle kaydediliyordu
  (ör. Hatay/Yayladağı ve Şanlıurfa/Akçakale "Adana" altında görünüyordu). Önceden indirilmiş veriler uygulama ilk açıldığında internet gerekmeden
  düzeltilir; eski veri paketleri de içe aktarılırken düzeltilir. Koordinatlar ve haritadaki yerler zaten doğruydu.
- İndirme sonunda gerçekte saklanan alan sayısı yazılır (34.771 yerine 1.406; aradaki fark aynı alanların yinelenmesiydi, kayıp alan yok).
- AFAD verisinin kapsamının kısmi olduğu açıkça belirtilir: kaynakta Adana için kayıt yok, Osmaniye (4) ve Diyarbakır (1) için çok az.
  Bu illerde OpenStreetMap toplanma noktalarını da indirin.

## 1.4.1 – 2026-12-25

### Düzeltmeler
- **Kiwix içerikleri yeniden indirilebiliyor:** Kiwix kataloğunun adres biçimi değiştiği için Vikipedi, Vikisöz, WikiMed gibi hiçbir ZIM paketi
  kurulamıyordu ("meta4 çözümlenemedi").
- **Veri güvenliği:** veri klasörünü taşıma ve kasa şifresini değiştirme yarıda kesilirse veri kaybolmaz; taşıma başarısız olursa eski klasöre dönülür.
- **İndirmeler:** duraklat / sürdür / yeniden dene daha sağlam; "dosya yok" gibi kalıcı hatalar boşuna yeniden denenmez, bozuk yarım dosya atılır.
  Doğrulama özeti olmayan ZIM ve araçlar kurulmaz.
- **Harita:** seçilen harita hatırlanır; ekran kartı haritayı çizemezse açıklama gösterilir; koyu temada yakınlaştırma düğmeleri, ölçek ve kaynak yazısı okunur.
- **Arama:** Türkçe büyük/küçük harf ve aksan farkı gözetilmez; toplanma ve sağlık noktaları uzaklığa göre sıralanır. "Sonuç yok" yalnızca gerçekten arama yapılınca yazar.
- Geçersiz koordinatlar (ör. 95 enlem) artık kaydedilmez; ondalık virgül kabul edilir.
- Araçlar: birim, su, güç, güneş ve zamanlayıcı araçları boş ya da eksi değerlerde anlamsız sonuç göstermez.
- Dar pencerede "İlk yardım" ve "Telsiz" sayfaları sağa taşmıyor.

### İyileştirmeler
- **Belge kasası** 15 dakika işlem yapılmazsa hangi sayfada olursanız olun kilitlenir; eklenemeyen dosyalar adıyla bildirilir.
- Zamanlayıcı sayfa değiştirince durmaz; güç hesabı listesi saklanır.
- Yer aramasında "Maraş", "Antep" ve "Urfa" ilgili ili bulur.
- Veri klasörü bulunamazsa (ör. USB çıkarılmışsa) uyarı ve "Yeniden dene" düğmesi çıkar.
- Tarayıcıda açılamayan bağlantılar panoya kopyalanır ve bildirilir.
- Arka uçtan gelen yaklaşık 90 mesaj daha İngilizce arayüzde çevriliyor.

## 1.4.0 – 2026-12-21

### Yazdırma ve PDF
- **Dikey / yatay sayfa yönü:** "Yazdır" ve "PDF kaydet" düğmelerinin yanındaki "Dikey/Yatay" düğmesiyle sayfa yönü seçilir;
  seçim hatırlanır ve hem yazıcı çıktısına hem PDF dosyasına (A4) uygulanır.

### Veri klasörü ve içe aktarma
- **Klasör seçilince veriler kendiliğinden eklenir:** veri klasörü seçildiğinde, taşındığında ve uygulama her açıldığında
  `maps/`, `zim/`, `turkiye/` ve `library_tr/` klasörlerine konmuş haritalar, ZIM içerikleri, Türkiye veri paketleri ve belgeler bulunup kaydedilir.
- **Doğru adlandırma:** dosyalar katalogla eşleştirilir (ör. `wikipedia_tr_all_nopic_2026-09.zim` → "Türkçe Vikipedi (resimsiz)", `map-tr-il-46.pmtiles` →
  "Kahramanmaraş il haritası"); paket listesinde "kurulu" olarak görünür. Katalogda olmayan dosyalara okunaklı ad verilir.
- **İçe aktar pencereleri:** "ZIM / Harita / Veri paketi / Belge içe aktar" önce veri klasöründeki ilgili alt klasörü listeler; "Başka yerden seç…"
  dosya penceresini o klasörde açar. Büyük dosyaların kopyalanması artık arayüzü dondurmaz.
- Ayarlar › Veri ve Depolama: klasörlerin anlaşılır adları, dosya sayıları, her klasörü açma ve içe aktarma düğmeleri; "Klasörü aç", "Klasörü tara"
  ve **"Mevcut klasörü kullan"** (ör. USB bellekteki hazır veriye geçiş).
- Düzeltme: zaten `EG_AFET_Veri` adlı bir klasör seçilerek taşıma yapılınca iç içe `EG_AFET_Veri\EG_AFET_Veri` oluşuyordu.

### Harita
- **Kayıtlı yerler yönetimi:** yeni nokta ekleme (tür, ad, not, koordinat; haritadan, konumumdan veya harita merkezinden), düzenleme, silme
  (bildirimdeki "Geri al" ile geri alınabilir). Haritadaki noktaya tıklayınca "Düzenle / Sil"; herhangi bir yere "Buraya nokta kaydet".
- Ev / İş / Okul kaydı artık yerinde güncellenir; sol panel gizlenip gösterilebilir.

### Çıktı ve PDF
- Her sayfada **Yazdır** ve **PDF kaydet** düğmeleri (Windows'ta doğrudan PDF dosyası; diğer sistemlerde yazdırma penceresi).
  Çıktı açık renkli basılır; menüler ve düğmeler gizlenir, üstte sayfa adı ve tarih yazar. Harita da yazdırılabilir.

### Kullanım kolaylığı
- Ayarlar açıkken sol menü kapanmıyor. Menü öğeleri ve form alanları daha büyük; küçük (zor tıklanan) alanlar kaldırıldı.
- Kopyalama ve ayar değiştirme gibi işlemler artık her zaman sonuç bildirimi gösteriyor.

## 1.3.0 – 2026-12-13

### Ad ve görünüm
- Uygulamanın adı **EG AFET** oldu; yeni simge (kalkan, ev ve deprem dalgası). Ayarlar ve indirilen veriler korunur;
  yükleyici eski "EG ACIL" kurulumunu verileri silmeden kaldırır. Mevcut `EG_ACIL_Veri` klasörü aynen kullanılmaya devam eder.
- Windows'un siyah başlık çubuğu kaldırıldı: üst şerit tek parça; küçült / büyüt / kapat düğmeleri şeridin sağında, şerit sürüklenebilir.

### Yapay zekâ (yeniden yazıldı)
- **Ayrı program gerekmez:** Ollama kaldırıldı. Yapay zekâ motoru (llama.cpp) uygulamanın içinden tek tıkla indirilir ve çalışır;
  ekran kartı (Vulkan) varsa kullanılır, yoksa işlemciyle çalışır.
- **LM Studio tarzı model yönetimi:** önerilen model kataloğu (donanıma göre "Ekran kartında hızlı / Çalışır, daha yavaş / Sınırda / Çok büyük"
  etiketiyle), Hugging Face'te arama ve istenen GGUF dosyasını indirme, kurulu modelleri seçme/silme. Ollama ile indirilmiş modeller
  yeniden indirmeden aktarılabilir.
- **İki sohbet kipi:** *Genel sohbet* (her konuda) ve *Verilerimle* (kütüphane, rehber, ZIM ve isteğe bağlı kasadan kaynak göstererek;
  veride yoksa bunu söyler ve genel bilgiyle cevaplar). Kaynaksız cevaplarda "Genel sohbette sor" düğmesi.
- **Çalıştığı artık görünüyor:** "Verileriniz taranıyor → Model belleğe yükleniyor… 12 sn → Soru okunuyor → Düşünüyor → Yazıyor" aşamaları,
  geçen süre, hız (token/sn), kullanılan ekran kartı ve GPU'daki katman sayısı. Durdur, yeniden dene, kopyala.
- Sohbetler kaydedilir (yeni sohbet, sohbet listesi, silme). "Düşünerek cevapla" seçeneği ve katlanabilir düşünme alanı.
- "selam" gibi kısa mesajlarda kaynak aranmıyor; ilgisiz kaynaklar (ör. eşleşmeyen sayfalar) artık listelenmiyor.
- Ayarlar → Yapay zekâ: ekran kartı kullanımı ve bağlam boyutu.

### Çeviri
- İngilizce arayüz gözden geçirildi; eski/eksik metinler düzeltildi. Arka uçtan gelen ilerleme ve hata mesajları
  (indirme, içe aktarma, yapay zekâ) artık İngilizce arayüzde İngilizce gösteriliyor.

### Geliştirme
- Proje temizliği: kullanılmayan arka uç komutları (`installed_list`, `import_run`, `vault_rename`), Ollama uyumluluk kalıntıları,
  11 kullanılmayan çeviri anahtarı, boş/kullanılmayan dosyalar ve eski adla kalan derleme önbellekleri kaldırıldı.
  Eski sürümden kalan Ollama indirme görevleri açılışta kayıttan silinir.
- `npm run release`: derlemeden önce eski sürümlerin yükleyicilerini ve paket çıktılarını siler, yalnızca yeni yükleyiciyi `release/`'e koyar.

## 1.2.0 – 2026-12-13

### Düzeltmeler
- **Veri indirme saatler sürüyordu:** Overpass sunucularının çoğu engelli/bozuk olduğundan iller tek tek uzun beklemelerle deneniyordu.
  Sağlık, geçici barınma ve yerleşim verileri artık HOT/HDX'in haftalık hazır Türkiye dosyalarından **saniyeler içinde** iniyor
  (sağlık ~30 bin, barınma ~37 bin, yerleşim ~47 bin kayıt). OSM toplanma noktaları tek sorguda (~15 sn) alınıyor.
  Hazır dosyaya ulaşılamazsa çalışan Overpass sunucusuyla il il (3 paralel) indirmeye düşülür; bozuk sunucular hemen atlanır.
- **Duraklat/İptal geç yanıt veriyordu:** görev artık anında (≈0,1 sn) duruyor, düğmeler hemen tepki veriyor.
- İçe aktarmalarda "0 B/s" yerine "12/81 il" gibi anlamlı ilerleme gösteriliyor.
- **Dünya + Türkiye haritası birlikte görünmüyordu:** kurulu tüm haritalar artık üst üste birleşik çiziliyor (ayrıntılı harita üstte);
  harita sayfası kenar boşluksuz tam ekran.
- Takılan bağlantılar 2 dk veri gelmezse kesilip kaldığı yerden yeniden deneniyor (7 deneme, artan bekleme).

### Yenilikler
- **Açılışta otomatik güncelleme** (Ayarlar → Veri ve depolama'dan kapatılabilir): internet varken depremler açılışta ve her 10 dakikada
  bir yenilenir; Türkiye ve çevresinde M4.5+ yeni deprem olursa bildirim gösterilir. 30 günden eski küçük veri paketleri günde bir kez
  kendiliğinden güncellenir; büyük paketler (harita, ZIM) için yalnızca bildirim çıkar.
- Depremler sayfasında "Haritada göster" tüm depremleri ve fay hatlarını Türkiye görünümünde açar.

## 1.1.0 – 2026-12-12

### Düzeltmeler
- **İndirilen haritalar görünmüyordu:** MapLibre'nin CSS'i harita kutusunun konumunu ezdiği için harita 0 piksel yüksekliğe sıkışıyordu. Düzeltildi; harita açıldığında ya da başka harita seçildiğinde indirilen bölgeye kendiliğinden gidiliyor.
- **ZIM içerikleri açılmıyordu:** kiwix-serve, Windows'ta "/" içeren veya Türkçe karakterli (ör. "Masaüstü") yolları açamadığı için hemen kapanıyor, Kütüphane de "okuyucu kurulu değil" gösteriyordu. ZIM dosyaları artık klasörden yalın adlarıyla veriliyor; okuyucu açılamazsa gerçek neden ve "Yeniden dene" gösteriliyor, günlük `cache/kiwix-serve.log` dosyasına yazılıyor.
- JavaScript ile çalışan ZIM sayfaları (zimit/zimgit, PhET…) "Yükleniyor" ekranında kalıyordu; bu sayfalar artık yerel sunucudan yalıtılmış çerçevede açılıyor.
- Okuyucu başlatma ve makale/arama istekleri zaman aşımlı; hiçbir işlem sonsuza kadar beklemiyor.
- go-pmtiles ve il haritası indirmelerinde "SHA-256 değeri bulunamadı" hatası giderildi (GitHub sürüm özetleri kullanılıyor).
- OpenStreetMap (Overpass) indirmelerinde "yanıt çözümlenemedi" hatası giderildi: yanıtlar doğrulanıyor, sunucu meşgulse
  artan beklemeyle diğer sunucular deneniyor, il il ilerleme kaydediliyor ve yeniden denendiğinde yalnızca eksik iller indiriliyor.
- AFAD toplanma alanı ve fay verisi indirmeleri geçici ağ hatalarında yeniden deniyor.
- "İl haritasını indir" artık hemen tepki veriyor: il sınırları uygulamaya gömülü, durum aynı kartta ve bildirimle gösteriliyor.
- Araç kurulumu ile harita çıkarma arasındaki olası kilitlenme giderildi; aynı il iki kez kuyruğa eklenemiyor.
- Yer imleri artık kaldırılabiliyor (okuyucudaki düğme ekle/kaldır arasında geçiş yapıyor, Yer imleri sekmesinde "Kaldır").
- Veri paketi kaldırıldığında "kaldığı yerden devam" kayıtları da temizleniyor.
- Yapay zekâ model indirmesi hata verirse nedeni ve "Yeniden dene" düğmesi gösteriliyor; Ollama kurulumu bitince durum kendiliğinden yenileniyor.

### Yenilikler
- Her sayfa kendi verisini doğrudan indirebiliyor (Sağlık, Toplanma Alanları, Faylar, Kütüphane, Harita); Paket Yöneticisi'ne gitmek gerekmiyor.
- İl, ilçe, mahalle ve ülke seçimleri yazarak aranabiliyor (Türkçe karakter duyarsız).
- İl haritası ayrıntı düzeyleri (Genel / Mahalle / Sokak) ne göstereceğini ve tahmini boyutunu açıklıyor.
- İndirilen içerikler her listede en üstte; Kütüphane "İndirilen içerikler" sekmesiyle açılıyor.
- İşlem sonuçları ekranın sağ altında bildirim olarak gösteriliyor.
- Uygulama büyütülmüş pencereyle açılıyor; düğmeler daha büyük ve kolay tıklanır.
- Geliştirici belgeleri: `AGENTS.md`, `CLAUDE.md`, `docs/`.

## 1.0.0
- İlk sürüm.
