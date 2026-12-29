# Mimari kararlar

Her karar: bağlam → karar → sonuç. Yeni kararlar sona eklenir; eskiler silinmez, gerekirse "yerini aldı" notu düşülür.

### K1 – Tauri 2 + Svelte 5
Küçük yükleyici (<20 MB) ve düşük bellek hedefi. Electron elendi. Sonuç: Windows yükleyicisi ≈5 MB.

### K2 – kiwix-tools gömülmez
GPL-3.0 lisansı nedeniyle MIT uygulamaya gömülmez; ilk kullanımda resmi sunucudan indirilir ve MD5 ile doğrulanır.

### K3 – Aktif faylar için GEM, MTA değil
MTA Diri Fay Haritası'nın yeniden dağıtım lisansı açık değil. GEM Global Active Faults (CC BY-SA 4.0) kullanılır.

### K4 – AFAD toplanma alanları GitHub aynasından
AFAD sitesi otomatik erişime kapalı. RKursatV açık veri aynası (10 il için sorgulanmış) + diğer yerler için OSM `emergency=assembly_point`.
Dosyalardaki il → ilçe → mahalle başlıkları alanın yerini değil **sorgulanan mahalleyi** gösterir: 12/2026'da 34.771 başvuru yalnızca
1.406 ayrı alana işaret ediyor ve çoğu başka ilde (Adana dosyasındaki 2.876 başvurunun hiçbiri Adana'da değil). Bu yüzden il `il_adi`ndan,
yoksa koordinattan alınır ve alanlar kimliğe göre bir kez saklanır. Eski sürümün yazdığı yanlış iller veritabanı açılırken bir kez düzeltilir
(`turkiye::repair_afad_provinces`).

### K5 – Nöbetçi eczane sunulmaz
Günlük değişir, çevrimdışı tutulamaz. Kullanıcıya açık uyarı gösterilir.

### K6 – GitHub sürüm özetleri (digest) ile doğrulama (v1.1)
go-pmtiles artık `checksums.txt` yayımlamıyor; GitHub API her dosya için `digest: sha256:…` veriyor.
`download::github_asset_sha256` önce bu alanı, yoksa checksums dosyasını kullanır. Ollama için de yedek.

### K7 – Overpass için dayanıklı istemci ve il bazında devam (v1.1)
Overpass yoğunken 200 koduyla HTML veya yarım JSON döndürebiliyor ("error decoding response body").
Yanıt metin olarak okunup doğrulanır; aynalar arasında artan beklemeyle denenir; tamamlanan iller `kv`'de saklanır,
başarısız iller tek hata mesajında listelenir ve ▶ ile yalnızca onlar yeniden denenir.

### K8 – İl sınır kutuları gömülü (v1.1)
İl haritası için Overpass'tan sınır sorgulamak yavaş/güvenilmezdi ve "İl haritasını indir" tepkisiz görünüyordu.
geoBoundaries (gbOpen TUR ADM1, CC BY-SA) verisinden 81 ilin `bbox` ve `area_km2` değeri `catalog/provinces.json`'a gömüldü.

### K9 – Sayfa içi indirme ve bildirimler (v1.1)
Boş sayfalardan Paket Yöneticisi'ne yönlendirme ve sayfa üstündeki hata kutuları kullanıcı tarafından fark edilmiyordu.
Her sayfa kendi verisini `DownloadPanel` ile indirir; tüm işlem sonuçları `toast` ile ekranın altında gösterilir.

### K10 – Araç görevleri eşzamanlılık sınırından muaf (v1.1)
Sınır 1 iken harita çıkarma görevi yuvayı tutup go-pmtiles kurulumunu bekletebiliyordu (kilitlenme).
`tool-*` görevleri sınırı aşar; `run_extract` araç kurulana kadar bekler.

### K12 – Etkileşimli ZIM sayfaları doğrudan yerel sunucudan (v1.1)
Okuyucu güvenlik için betikleri silip `srcdoc` ile gösteriyordu; JavaScript'e dayalı ZIM'ler (zimit/zimgit, PhET) boş kalıyordu.
`kiwix::needs_js` betikler silinince metin kalmayan sayfaları işaretler; bunlar `http://127.0.0.1:<port>` kaynağından
`sandbox="allow-scripts allow-same-origin"` çerçevede açılır. Kaynak uygulamadan farklı olduğu için Tauri komutlarına erişemez.
CSP `frame-src` buna göre genişletildi.

### K11 – Pencere büyütülmüş açılır (v1.1)
Kullanıcı isteği: `tauri.conf.json → "maximized": true`.

### K13 – Ollama yerine gömülü llama.cpp (v1.3)
Kullanıcı ayrı bir program (Ollama) kurmak istemedi; ayrıca yapay zekânın çalışıp çalışmadığı anlaşılmıyordu.
Karar: MIT lisanslı llama.cpp `llama-server` ilk kullanımda uygulamanın içine indirilir ve yalnızca 127.0.0.1'de çalışır; modeller
Hugging Face'ten GGUF olarak indirilir. Yükleme/okuma/düşünme/yazma aşamaları olay olarak arayüze iletilir.
Sonuç: Ollama komutları ve kurulum akışı kaldırıldı; önceden Ollama ile indirilmiş modeller yeniden indirmeden aktarılabilir.

### K14 – Genel sohbet + "verilerimle" kipi (v1.3)
Yalnızca indirilen verilere dayanan asistan, veride olmayan sorularda işe yaramıyordu. Varsayılan kip genel sohbettir;
"Verilerimle" kipi kaynak gösterir, kaynakta bilgi yoksa bunu açıkça söyleyip genel bilgiyle devam eder.

### K15 – Ad değişikliği: EG ACİL → EG AFET (v1.3)
Görünen ad, simge, pencere başlığı, yükleyici ve belgeler "EG AFET" oldu. Ayarlar ve tarayıcı deposu kaybolmasın diye
uygulama kimliği `me.muhendis.egacil` ve `egacil.kv.` öneki **değiştirilmedi**. Yeni veri klasörü adı `EG_AFET_Veri`; mevcut
`EG_ACIL_Veri` klasörü bulunursa olduğu gibi kullanılır (`config::LEGACY_ROOT_NAME`). Yükleyici, eski "EG ACIL" kurulumunu
verileri silmeden kaldırır (`src-tauri/windows/hooks.nsh`).

### K16 – Özel başlık çubuğu (v1.3)
Windows'un siyah başlık çubuğu uygulamanın mavi üst şeridinden ayrı duruyordu. `decorations: false` ile tek şerit kullanılır.

### K17 – Arka uç metinlerinin çevirisi (v1.3)
Rust tarafındaki ilerleme ve hata metinleri Türkçedir. İngilizce arayüzde `src/lib/i18n/backend.ts → bt()` bilinen kalıpları çevirir;
yeni bir arka uç mesajı eklendiğinde buraya da kalıp ekleyin.
