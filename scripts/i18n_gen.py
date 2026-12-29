#!/usr/bin/env python3
# EG AFET i18n üreticisi: her anahtar için (tr, en) çifti; iç içe JSON yazar.
import json, sys, os

OUT = sys.argv[1]
S = {}

def add(prefix, d):
    for k, v in d.items():
        S[(prefix + '.' + k) if prefix else k] = v

add('a11y', {'skip': ('Ana içeriğe geç', 'Skip to main content')})
add('section', {'label': ('Bölüm', 'Section'), 'world': ('Dünya', 'World'), 'turkey': ('Türkiye', 'Türkiye')})
add('net', {'online': ('Çevrim içi', 'Online'), 'offline': ('Çevrimdışı', 'Offline')})
add('nav', {
    'label': ('Ana menü', 'Main menu'), 'dashboard': ('Pano', 'Dashboard'), 'library': ('Kütüphane', 'Library'), 'map': ('Harita', 'Map'),
    'assistant': ('Yapay Zekâ', 'AI Assistant'), 'tools': ('Acil Durum Araçları', 'Emergency Tools'), 'assembly': ('Toplanma Alanları', 'Assembly Areas'),
    'health': ('Sağlık Noktaları', 'Health Facilities'), 'quakes': ('Depremler ve Fay Hatları', 'Earthquakes & Faults'), 'guide': ('Hayatta Kalma Rehberi', 'Survival Guide'),
    'vault': ('Belge Kasası', 'Document Vault'), 'packages': ('İndirme ve Paket Yöneticisi', 'Downloads & Packages'), 'settings': ('Ayarlar', 'Settings'),
    'turkey_group': ('Türkiye', 'Türkiye'), 'running': ('{n} indirme sürüyor', '{n} downloads running'),
})
add('common', {
    'add': ('Ekle', 'Add'), 'address': ('Adres', 'Address'), 'back': ('Geri', 'Back'), 'cancel': ('Vazgeç', 'Cancel'), 'clear': ('Temizle', 'Clear'),
    'close': ('Kapat', 'Close'), 'copied': ('Kopyalandı', 'Copied'), 'copy': ('Kopyala', 'Copy'), 'data_date': ('Veri tarihi', 'Data date'),
    'district': ('İlçe', 'District'), 'download': ('İndir', 'Download'), 'import_file': ('Dosyadan içe aktar', 'Import from file'),
    'language': ('Dil', 'Language'), 'loading': ('Yükleniyor…', 'Loading…'), 'name': ('Ad', 'Name'),
    'needs_internet': ('Bu işlem için internet bağlantısı gerekir. Çevrimdışı içerikler etkilenmez.', 'This action needs an internet connection. Offline content is not affected.'),
    'neighborhood': ('Mahalle', 'Neighbourhood'), 'next': ('Sonraki', 'Next'), 'phone': ('Telefon', 'Phone'), 'prev': ('Önceki', 'Previous'),
    'province': ('İl', 'Province'), 'remove': ('Kaldır', 'Remove'),
    'reset': ('Sıfırla', 'Reset'), 'save': ('Kaydet', 'Save'), 'saved': ('Kaydedildi', 'Saved'), 'search': ('Ara', 'Search'), 'set': ('Ayarla', 'Set'),
    'show_on_map': ('Haritada', 'On map'), 'source': ('Kaynak', 'Source'), 'sources': ('Kaynaklar', 'Sources'),
})
add('compass', {k: v for k, v in zip(
    ['N', 'NNE', 'NE', 'ENE', 'E', 'ESE', 'SE', 'SSE', 'S', 'SSW', 'SW', 'WSW', 'W', 'WNW', 'NW', 'NNW'],
    [('K', 'N'), ('KKD', 'NNE'), ('KD', 'NE'), ('DKD', 'ENE'), ('D', 'E'), ('DGD', 'ESE'), ('GD', 'SE'), ('GGD', 'SSE'), ('G', 'S'), ('GGB', 'SSW'), ('GB', 'SW'), ('BGB', 'WSW'), ('B', 'W'), ('BKB', 'WNW'), ('KB', 'NW'), ('KKB', 'NNW')])})
add('tasks.state', {
    'queued': ('Sırada', 'Queued'), 'running': ('İndiriliyor', 'Running'), 'paused': ('Duraklatıldı', 'Paused'), 'verifying': ('Doğrulanıyor', 'Verifying'),
    'done': ('Tamamlandı', 'Done'), 'error': ('Hata', 'Error'), 'canceled': ('İptal edildi', 'Canceled'),
})

# ----------------------------------------------------------------- Ayarlar
add('settings', {'title': ('Ayarlar', 'Settings'), 'back': ('Geri', 'Back')})
add('settings.menu', {
    'appearance': ('Görünüm', 'Appearance'), 'data': ('Veri ve Depolama', 'Data & Storage'), 'ai': ('Yapay Zekâ', 'AI'),
    'help': ('Yardım / hızlı başlangıç', 'Help / quick start'), 'feedback': ('Geri bildirim', 'Feedback'), 'about': ('Hakkında', 'About'),
    'disclaimer': ('Sorumluluk reddi', 'Disclaimer'),
})
add('settings.appearance', {
    'title': ('Görünüm', 'Appearance'), 'subtitle': ('Tema, renk şablonu, dil ve yazı boyutu', 'Theme, colour template, language and text size'),
    'theme': ('Tema', 'Theme'), 'theme_desc': ('Açık, koyu ya da sistemle aynı', 'Light, dark or same as system'),
    'system': ('Sistem', 'System'), 'light': ('Açık', 'Light'), 'dark': ('Koyu', 'Dark'),
    'lang': ('Dil', 'Language'), 'lang_desc': ('Arayüz dili; değişiklik hemen uygulanır', 'Interface language; changes apply immediately'),
    'size': ('Arayüz ve düğme boyutu', 'Interface and button size'), 'size_desc': ('Arayüz yazı ve simge boyutu', 'Interface text and icon size'),
    'small': ('Küçük', 'Small'), 'medium': ('Orta', 'Medium'), 'large': ('Büyük', 'Large'), 'xlarge': ('Çok büyük', 'Extra large'),
    'template': ('Renk şablonu', 'Colour template'), 'template_desc': ('Arayüzün vurgu ve zemin renkleri', 'Accent and background colours of the interface'),
})
add('theme', {
    'eg.name': ('EG Siyah-Sarı', 'EG Black-Yellow'), 'eg.desc': ('Varsayılan, yüksek karşıtlık', 'Default, high contrast'),
    'grafit.name': ('Grafit', 'Graphite'), 'grafit.desc': ('Gri zemin, camgöbeği vurgu', 'Grey background, teal accent'),
    'gece.name': ('Gece', 'Night'), 'gece.desc': ('Lacivert zemin, kehribar vurgu', 'Navy background, amber accent'),
    'celik.name': ('Çelik', 'Steel'), 'celik.desc': ('Çelik zemin, yeşil vurgu', 'Steel background, green accent'),
})
add('settings.data', {
    'title': ('Veri ve Depolama', 'Data & Storage'), 'subtitle': ('Veri klasörü, disk kullanımı ve indirme ayarları', 'Data folder, disk usage and download settings'),
    'folder': ('Veri klasörü', 'Data folder'), 'move': ('Klasörü taşı', 'Move folder'),
    'move_pick': ('Yeni konumu seçin (EG_AFET_Veri bu klasörün içine taşınır)', 'Choose the new location (EG_AFET_Veri will be moved inside it)'),
    'moving': ('Taşınıyor: {a} / {b}', 'Moving: {a} / {b}'), 'used': ('Kullanılan', 'Used'), 'free': ('Boş alan', 'Free space'),
    'last_update': ('Son güncelleme', 'Last update'), 'concurrency': ('Eşzamanlı indirme sayısı', 'Concurrent downloads'),
    'concurrency_desc': ('Aynı anda en fazla kaç dosya indirilsin', 'Maximum number of files downloaded at the same time'),
    'mirrors': ('Harita aynaları', 'Map mirrors'),
    'mirrors_desc': ('Protomaps dünya haritası için ek HTTPS ayna adresleri veya yerel .pmtiles dosya yolu (ör. kendi sunucunuz, HAS_Disk benzeri disk). {key} yer tutucusu yapı adına dönüşür.', 'Extra HTTPS mirror URLs or a local .pmtiles path for the Protomaps planet map (e.g. your own server, a HAS_Disk-like drive). {key} is replaced by the build name.'),
    'mirror_ph': ('https://ornek.org/{key} veya D:\\harita\\planet.pmtiles', 'https://example.org/{key} or D:\\maps\\planet.pmtiles'),
    'check_sources': ('Kaynakları sına', 'Test sources'), 'official': ('resmi', 'official'), 'no_sources': ('Erişilebilir kaynak bulunamadı', 'No reachable source found'),
})
add('settings.ai', {
    'title': ('Yapay Zekâ', 'AI'), 'subtitle': ('Yerleşik yapay zekâ motoru ayarları', 'Built-in AI engine settings'),
    'gpu': ('Ekran kartını kullan', 'Use the graphics card'), 'gpu_desc': ('Açıkken model mümkün olduğunca ekran kartına yüklenir (çok daha hızlı). Bellek hatası alırsanız kapatın.', 'When on, the model is loaded onto the graphics card as far as possible (much faster). Turn off if you get memory errors.'),
    'ctx': ('Bağlam boyutu', 'Context size'), 'ctx_desc': ('Modelin bir sohbette aynı anda dikkate aldığı metin miktarı. Büyük değer daha uzun sohbet sağlar ama daha çok bellek kullanır.', 'How much text the model considers at once in a chat. Larger values allow longer chats but use more memory.'),
    'zim': ('ZIM içeriklerini kullan', 'Use ZIM content'), 'zim_desc': ('Cevaplarda kurulu Wikipedia vb. içeriklerde arama yapılır', 'Answers search installed Wikipedia etc.'),
    'vault': ('Belge Kasasını kullan', 'Use Document Vault'), 'vault_desc': ('Kasa açıkken ve belge için izin verdiyseniz cevaplarda kullanılır', 'Used only while the vault is unlocked and for documents you allowed'),
})
add('about', {
    'title': ('EG AFET hakkında', 'About EG AFET'),
    'subtitle': ('Acil durumlar için bilgiyi önceden indirin; internet ve elektrik kesildiğinde bile erişin.', 'Download knowledge for emergencies in advance; access it even when internet and power are out.'),
    'website': ('İnternet sitemiz', 'Our website'), 'open_external': ('Tarayıcıda aç', 'Open in browser'),
    'contributors': ('Katkıda bulunanlar', 'Contributors'), 'email': ('E-posta:', 'E-mail:'),
    'role_map': ('Harita Mühendisi', 'Geomatics Engineer'), 'role_cs': ('Bilgisayar Mühendisi', 'Computer Engineer'),
    'note_title': ('Önemli not', 'Important note'),
    'note_text': ('Wikipedia, Kiwix, OpenStreetMap, Hugging Face ve AFAD adları ilgili sahiplerine aittir. EG AFET bu kuruluşlarla bağlantılı değildir ve resmi bir devlet uygulaması değildir. İçerikler açık lisanslı kaynaklardan alınır; lisans ve kaynak bilgileri her pakette gösterilir.',
                  'Wikipedia, Kiwix, OpenStreetMap, Hugging Face and AFAD names belong to their respective owners. EG AFET is not affiliated with these organisations and is not an official government application. Content comes from openly licensed sources; licence and source information is shown for every package.'),
    'caution_title': ('Dikkat edilmesi gereken', 'Please note'),
    'caution_text': ("EG AFET resmi uyarı ve kurtarma hizmetlerinin yerine geçmez. Acil durumda önce 112'yi arayın. Çevrimdışı veriler indirildiği tarih kadar günceldir; toplanma alanı ve sağlık noktası bilgilerini internet varken düzenli olarak güncelleyin.",
                     'EG AFET does not replace official warning and rescue services. In an emergency call 112 first. Offline data is only as current as its download date; update assembly area and health facility data regularly while you have internet.'),
    'thanks': ('Teşekkür / ilham alınan projeler', 'Thanks / projects that inspired us'),
    'thanks_text': ('EG AFET aşağıdaki açık kaynak projelerden ilham almıştır.', 'EG AFET was inspired by the following open-source projects.'),
    'version': ('Sürüm', 'Version'), 'license': ('Lisans', 'Licence'), 'third_party': ('Üçüncü taraf lisansları', 'Third-party licences'),
    'footer': ('EG AFET bir <strong>EG ARGE MÜHENDİSLİK</strong> ürünüdür.', 'EG AFET is a product of <strong>EG ARGE MÜHENDİSLİK</strong>.'),
})
add('help', {
    'title': ('Yardım / hızlı başlangıç', 'Help / quick start'), 'subtitle': ('EG AFET’i birkaç adımda hazır hâle getirin', 'Get EG AFET ready in a few steps'),
    'faq_title': ('Sık sorulan sorular', 'Frequently asked questions'),
})
S['help.steps'] = ([
    {'title': 'Veri klasörünü seçin', 'text': 'İlk açılışta tüm içeriklerin saklanacağı klasörü seçin. Büyük paketler için harici disk veya USB bellek kullanabilirsiniz.'},
    {'title': 'Temel paketi indirin', 'text': 'İndirme ve Paket Yöneticisi’nde “Temel” profilini seçin. ZIM okuyucu, harita ve Türkiye verileri birlikte kurulur.'},
    {'title': 'Konumunuzu ve ev adresinizi kaydedin', 'text': 'Harita sayfasında konumunuzu ve evinizi işaretleyin; Pano en yakın toplanma alanını gösterir.'},
    {'title': 'Acil durum çantanızı ve aile planınızı hazırlayın', 'text': 'Acil Durum Araçları’ndaki kontrol listesini doldurun ve aile planı kartını yazdırıp cüzdanınıza koyun.'},
    {'title': 'İsterseniz yapay zekâyı kurun', 'text': 'Yapay Zekâ → Modeller sekmesinde motoru ve donanımınıza önerilen modeli tek tıkla indirin. Ayrı bir program gerekmez; model indirildikten sonra sohbet internetsiz çalışır.'},
    {'title': 'Verileri düzenli güncelleyin', 'text': 'İnternet varken güncelleme denetimi yapın; toplanma alanları ve deprem listesi gibi veriler zamanla değişir.'},
], [
    {'title': 'Choose the data folder', 'text': 'On first launch choose the folder where all content is stored. You can use an external drive or USB stick for large packages.'},
    {'title': 'Download the Basic package', 'text': 'In Downloads & Packages choose the “Basic” profile. The ZIM reader, maps and Türkiye data are installed together.'},
    {'title': 'Save your location and home', 'text': 'Mark your location and home on the Map page; the Dashboard then shows the nearest assembly area.'},
    {'title': 'Prepare your emergency bag and family plan', 'text': 'Fill in the checklist in Emergency Tools and print the family plan card for your wallet.'},
    {'title': 'Optionally set up the AI', 'text': 'In AI → Models download the engine and the model recommended for your hardware with one click. No separate program is needed; once the model is downloaded, chat works without internet.'},
    {'title': 'Update data regularly', 'text': 'Check for updates while online; assembly areas and earthquake lists change over time.'},
])
S['help.faq'] = ([
    {'q': 'İnternet olmadan neler çalışır?', 'a': 'İndirdiğiniz tüm içerikler: kütüphane, harita, toplanma alanları, sağlık noktaları, rehber, araçlar ve kurulu yapay zekâ modeli. Yalnızca indirme ve deprem listesini yenileme internet ister.'},
    {'q': 'Verilerim bir yere gönderiliyor mu?', 'a': 'Hayır. Hesap, telemetri veya izleme yoktur. Uygulama yalnızca sizin başlattığınız indirmeler için, izin verilen resmi kaynaklara bağlanır.'},
    {'q': 'Veri klasörünü başka diske taşıyabilir miyim?', 'a': 'Evet. Ayarlar > Veri ve Depolama bölümünden ilerleme çubuğuyla taşıyabilirsiniz.'},
    {'q': 'İndirme yarıda kesilirse ne olur?', 'a': 'İndirmeler kaldığı yerden devam eder (HTTP Range). Her dosya SHA-256 ile doğrulanır; bozuk dosya kurulmaz.'},
    {'q': 'Belge Kasası şifremi unutursam?', 'a': 'Kasa AES-256 ile şifrelenir ve şifre hiçbir yerde saklanmaz; unutulan şifre kurtarılamaz. Şifrenizi güvenli bir yere not edin.'},
    {'q': 'Nöbetçi eczane bilgisi neden yok?', 'a': 'Nöbetçi eczaneler günlük değişir ve çevrimdışı güvenilir şekilde sunulamaz. Uygulama eczane konumlarını gösterir; nöbet bilgisini 112 veya il eczacı odasından doğrulayın.'},
], [
    {'q': 'What works without internet?', 'a': 'Everything you have downloaded: library, maps, assembly areas, health facilities, guide, tools and an installed AI model. Only downloads and refreshing the earthquake list need internet.'},
    {'q': 'Is my data sent anywhere?', 'a': 'No. There are no accounts, telemetry or tracking. The app only connects to allow-listed official sources for downloads you start.'},
    {'q': 'Can I move the data folder to another drive?', 'a': 'Yes. Use Settings > Data & Storage; the move shows a progress bar.'},
    {'q': 'What if a download is interrupted?', 'a': 'Downloads resume where they stopped (HTTP Range). Every file is verified with SHA-256; corrupted files are never installed.'},
    {'q': 'What if I forget my vault password?', 'a': 'The vault is encrypted with AES-256 and the password is stored nowhere; a forgotten password cannot be recovered. Keep it somewhere safe.'},
    {'q': 'Why is there no duty pharmacy information?', 'a': 'Duty pharmacies change daily and cannot be offered reliably offline. The app shows pharmacy locations; confirm duty status via 112 or the local chamber of pharmacists.'},
])
add('feedback', {
    'title': ('Geri bildirim', 'Feedback'), 'subtitle': ('Hata, öneri ve veri düzeltmelerini bize iletin', 'Send us bugs, ideas and data corrections'),
    'kind': ('Konu', 'Topic'), 'kinds.bug': ('Hata bildirimi', 'Bug report'), 'kinds.idea': ('Öneri', 'Suggestion'), 'kinds.data': ('Veri düzeltmesi', 'Data correction'),
    'message': ('Mesajınız', 'Your message'), 'placeholder': ('Ne oldu, ne bekliyordunuz? Mümkünse adımları yazın.', 'What happened and what did you expect? Please list the steps if possible.'),
    'send_mail': ('E-posta ile gönder', 'Send by e-mail'),
    'privacy': ('Mesajınız e-posta istemcinizde açılır; gönderene kadar hiçbir şey paylaşılmaz. Uygulama otomatik veri göndermez.', 'Your message opens in your e-mail client; nothing is shared until you send it. The app never sends data automatically.'),
})
add('disclaimer', {'title': ('Sorumluluk reddi', 'Disclaimer'), 'subtitle': ('Lütfen dikkatle okuyun', 'Please read carefully')})
S['disclaimer.items'] = ([
    {'title': 'Bilgilendirme amaçlıdır', 'text': 'Uygulamadaki tıbbi, hukuki ve afet bilgileri yalnızca bilgilendirme amaçlıdır; profesyonel tıbbi, hukuki veya resmi yönlendirmenin yerine geçmez.'},
    {'title': 'Yapay zekâ cevapları hatalı olabilir', 'text': 'Yerel yapay zekâ modeli yanlış, eksik veya güncel olmayan bilgi üretebilir. Önemli konularda cevapları gösterilen kaynaklarla ve resmi kaynaklarla karşılaştırın.'},
    {'title': 'Resmi kaynaklar esas alınmalıdır', 'text': "Acil durumda 112'yi arayın; AFAD, Sağlık Bakanlığı, Kandilli Rasathanesi ve yerel yönetimlerin resmi duyurularını esas alın."},
    {'title': 'Verilerin güncelliği', 'text': 'Çevrimdışı veriler indirildiği tarih kadar günceldir. Toplanma alanları, sağlık noktaları ve fay verileri değişebilir veya eksik olabilir.'},
    {'title': 'Sorumluluk', 'text': 'EG AFET “olduğu gibi” sunulur; geliştiriciler uygulamanın kullanımından doğabilecek doğrudan veya dolaylı zararlardan sorumlu tutulamaz.'},
], [
    {'title': 'For information only', 'text': 'Medical, legal and disaster information in the app is for information only and does not replace professional medical, legal or official guidance.'},
    {'title': 'AI answers may be wrong', 'text': 'The local AI model may produce incorrect, incomplete or outdated information. For important matters, check answers against the sources shown and official sources.'},
    {'title': 'Official sources take precedence', 'text': 'In an emergency call 112 and follow official announcements from AFAD, the Ministry of Health, Kandilli Observatory and local authorities.'},
    {'title': 'Data currency', 'text': 'Offline data is only as current as its download date. Assembly areas, health facilities and fault data may change or be incomplete.'},
    {'title': 'Liability', 'text': 'EG AFET is provided “as is”; the developers cannot be held liable for any direct or indirect damage arising from its use.'},
])
add('wizard', {
    'title': ('EG AFET’e hoş geldiniz', 'Welcome to EG AFET'),
    'subtitle': ('Önce tüm içeriklerin saklanacağı veri klasörünü seçin. Daha sonra Ayarlar’dan taşıyabilirsiniz.', 'First choose the data folder where all content will be stored. You can move it later in Settings.'),
    'section': ('Sürücü', 'Drive'), 'folder': ('Veri klasörü', 'Data folder'),
    'folder_desc': ('Büyük paketler için harici disk veya USB bellek seçebilirsiniz.', 'You can choose an external drive or USB stick for large packages.'),
    'free': ('{free} boş / {total}', '{free} free / {total}'), 'removable': ('Çıkarılabilir', 'Removable'), 'browse': ('Klasör seç…', 'Choose folder…'),
    'will_create': ('Şu klasör oluşturulacak:', 'This folder will be created:'),
    'low_space': ('Boş alan az: Temel paket için en az 6 GB önerilir.', 'Low free space: at least 6 GB is recommended for the Basic package.'),
    'start': ('Başla', 'Start'), 'pick': ('Veri klasörünü seçin', 'Choose the data folder'),
    'privacy': ('Hesap yok, telemetri yok. İnternete yalnızca sizin başlattığınız indirmeler için bağlanılır.', 'No account, no telemetry. The internet is used only for downloads you start.'),
})
add('dash', {
    'world_title': ('Dünya panosu', 'World dashboard'), 'world_subtitle': ('Genel hazırlık durumu ve hızlı erişim', 'Overall readiness and quick access'),
    'tr_title': ('Türkiye panosu', 'Türkiye dashboard'), 'tr_subtitle': ('Türkiye’ye özel afet hazırlığı ve hızlı erişim', 'Türkiye-specific disaster readiness and quick access'),
    'installed': ('Kurulu paket', 'Installed packages'), 'packages_section': ('bu bölümde', 'in this section'), 'disk': ('Disk', 'Disk'), 'free': ('{free} boş', '{free} free'),
    'last_update': ('Son güncelleme', 'Last update'), 'update_hint': ('İnternet varken güncellemeleri denetleyin', 'Check for updates while online'),
    'connection': ('Bağlantı', 'Connection'), 'online_hint': ('İndirme ve güncelleme yapılabilir', 'Downloads and updates are possible'),
    'offline_hint': ('İndirilmiş tüm içerikler çalışır', 'All downloaded content works'),
    'readiness': ('Hazırlık skoru', 'Readiness score'), 'data_ready': ('Temel veri paketleri', 'Basic data packages'), 'bag_ready': ('Acil durum çantası', 'Emergency bag'),
    'get_basic': ('Temel paketi indir', 'Download Basic package'), 'open_bag': ('Çantayı kontrol et', 'Check the bag'),
    'packages_status': ('Paket durumu', 'Package status'), 'no_packages': ('Henüz paket kurulmadı.', 'No packages installed yet.'),
    'downloads': ('İndirmeler', 'Downloads'), 'no_downloads': ('Etkin indirme yok.', 'No active downloads.'),
    'q_nearest': ('En yakın toplanma alanı', 'Nearest assembly area'),
    'q_nearest_nodata': ('Toplanma alanı verisi yok veya yakında alan bulunamadı', 'No assembly data or no area nearby'),
    'q_nearest_nohome': ('Haritada konumunuzu veya evinizi kaydedin', 'Save your location or home on the map'),
    'q_112': ('Acil çağrı', 'Emergency call'), 'q_112_text': ('Ambulans, itfaiye, polis, jandarma, AFAD', 'Ambulance, fire, police, gendarmerie, AFAD'),
    'q_guide': ('Hayatta kalma rehberi', 'Survival guide'), 'q_guide_text': ('İlk yardım, su, barınak, enkaz altında…', 'First aid, water, shelter, trapped under debris…'),
    'q_firstaid': ('İlk yardım', 'First aid'), 'q_firstaid_text': ('Adım adım hızlı ilk yardım rehberi', 'Step-by-step quick first aid guide'),
    'q_quakes': ('Son depremler', 'Recent earthquakes'), 'q_quakes_text': ('Kandilli, AFAD, EMSC, USGS', 'Kandilli, AFAD, EMSC, USGS'),
    'q_health': ('Sağlık noktaları', 'Health facilities'), 'q_health_text': ('Hastane, eczane, kan merkezi', 'Hospitals, pharmacies, blood centres'),
    'q_flash': ('Fener / SOS', 'Flashlight / SOS'), 'q_flash_text': ('Tam ekran ışık ve SOS sinyali', 'Full-screen light and SOS signal'),
    'q_numbers_world': ('Acil numaralar', 'Emergency numbers'), 'q_numbers_world_text': ('Ülkelere göre acil çağrı numaraları', 'Emergency numbers by country'),
    'q_map': ('Çevrimdışı harita', 'Offline map'), 'q_map_text': ('Yer arama, mesafe ve yön', 'Place search, distance and bearing'),
    'q_library': ('Kütüphane', 'Library'), 'q_library_text': ('Wikipedia, tıp ve hayatta kalma içerikleri', 'Wikipedia, medical and survival content'),
    'q_ai': ('Yapay zekâ asistanı', 'AI assistant'), 'q_ai_text': ('Genel sohbet ve verilerinize dayalı cevaplar', 'General chat and answers from your data'),
})

# ----------------------------------------------------------------- Paketler
add('pkg', {
    'title': ('İndirme ve Paket Yöneticisi', 'Downloads & Package Manager'),
    'subtitle': ('İçerik paketlerini seçin; indirmeler duraklatılabilir, kaldığı yerden sürer ve doğrulanır.', 'Choose content packages; downloads can be paused, resume where they stopped and are verified.'),
    'check_updates': ('Güncellemeleri denetle', 'Check for updates'), 'import_zim': ('ZIM içe aktar', 'Import ZIM'), 'import_map': ('Harita içe aktar', 'Import map'),
    'offline_note': ('Çevrimdışısınız. Kurulu paketler çalışır; yeni indirme için internet gerekir.', 'You are offline. Installed packages work; new downloads need internet.'),
    'started': ('{n} indirme kuyruğa alındı.', '{n} downloads queued.'), 'confirm_remove': ('Bu paket ve dosyaları silinsin mi?', 'Delete this package and its files?'),
    'updates': ('Güncellemeler', 'Updates'), 'no_updates': ('Tüm paketler güncel.', 'All packages are up to date.'), 'update': ('Güncelle', 'Update'),
    'queue': ('İndirme kuyruğu', 'Download queue'), 'clear_done': ('Bitenleri temizle', 'Clear finished'),
    'pause': ('Duraklat', 'Pause'), 'resume': ('Sürdür', 'Resume'), 'cancel': ('İptal', 'Cancel'),
    'catalog': ('Katalog', 'Catalogue'), 'custom': ('Özel seçim', 'Custom'),
    'disk_calc': ('{n} paket seçildi · gereken {req} · boş {free}', '{n} packages selected · needs {req} · free {free}'),
    'no_space': ('Yetersiz disk alanı', 'Not enough disk space'), 'select_hint': ('Bir profil seçin veya paketleri tek tek işaretleyin.', 'Choose a profile or tick packages individually.'),
    'install_selected': ('Seçilenleri indir', 'Download selected'),
    'province_map': ('İl haritası indir', 'Download a province map'),
    'download_province': ('İl haritasını indir', 'Download province map'),
    'installed': ('Kurulu', 'Installed'), 'size': ('Boyut', 'Size'), 'source': ('Kaynak', 'Source'), 'license': ('Lisans', 'Licence'), 'version': ('Sürüm', 'Version'),
    'other_installed': ('Diğer kurulu içerikler', 'Other installed content'),
    'import_pack': ('Veri paketi (SQLite) içe aktar', 'Import data pack (SQLite)'),
    'import_pack_hint': ('scripts/build_turkiye_pack.py ile hazırlanmış Türkiye veri paketini çevrimdışı yükler', 'Loads a Türkiye data pack prepared with scripts/build_turkiye_pack.py offline'),
    'kind.tool': ('Araçlar', 'Tools'), 'kind.map': ('Haritalar', 'Maps'), 'kind.dataset': ('Veri setleri', 'Datasets'), 'kind.zim': ('Kütüphane (ZIM)', 'Library (ZIM)'),
    'profile.temel': ('Temel', 'Basic'), 'profile.standart': ('Standart', 'Standard'), 'profile.tam': ('Tam', 'Full'),
})

# ----------------------------------------------------------------- Kütüphane
add('lib', {
    'title': ('Kütüphane', 'Library'),
    'subtitle_tr': ('Türkçe afet kütüphanesi ve çevrimdışı ZIM içerikleri', 'Turkish disaster library and offline ZIM content'),
    'subtitle_world': ('Wikipedia, tıp ve hayatta kalma içerikleri (ZIM) ile kendi belgeleriniz', 'Wikipedia, medical and survival content (ZIM) plus your own documents'),
    'tab.tr': ('Afet kütüphanesi', 'Disaster library'), 'tab.zim': ('ZIM içerikleri', 'ZIM content'), 'tab.catalog': ('Kiwix kataloğu', 'Kiwix catalogue'), 'tab.bookmarks': ('Yer imleri', 'Bookmarks'),
    'reader_tabs': ('Okuyucu sekmeleri', 'Reader tabs'), 'new_search': ('Arama', 'Search'), 'bookmark': ('Yer imi', 'Bookmark'), 'bookmarked': ('Yer imlerine eklendi.', 'Added to bookmarks.'),
    'print_pdf': ('PDF olarak kaydet', 'Save as PDF'), 'pages': ('Sayfalar', 'Pages'), 'page_n': ('Sayfa {n}', 'Page {n}'), 'page_of': ('{n} / {total}', '{n} / {total}'),
    'pages_n': ('{n} bölüm', '{n} sections'),
    'external_link_blocked': ('Dış bağlantılar çevrimdışı okuyucuda açılmaz.', 'External links are not opened in the offline reader.'),
    'search_ph': ('Afet belgelerinde ara (ör. “deprem çantası”, “enkaz”)', 'Search disaster documents (e.g. “emergency kit”, “debris”)'),
    'lang_all': ('Tümü', 'All'), 'no_results': ('Sonuç bulunamadı.', 'No results found.'), 'src.guide': ('Rehber', 'Guide'),
    'my_docs': ('Belgeler', 'Documents'), 'import_lang': ('Belge dili', 'Document language'),
    'import_files': ('Dosya ekle', 'Add files'), 'import_folder': ('Klasör ekle', 'Add folder'), 'import_url': ('Resmi bağlantıdan indir', 'Download from official link'),
    'url_note': ('AFAD, Kızılay, Sağlık Bakanlığı gibi izin verilen resmi alan adlarındaki PDF/TXT/MD dosyaları indirilebilir.', 'PDF/TXT/MD files from allow-listed official domains such as AFAD, Kızılay and the Ministry of Health can be downloaded.'),
    'url_queued': ('Belge indirme kuyruğuna alındı; bitince dizine eklenecek.', 'Document queued; it will be indexed when finished.'),
    'importing': ('İçe aktarılıyor…', 'Importing…'), 'imported': ('{n} belge eklendi.', '{n} documents added.'),
    'confirm_remove': ('Bu belge kütüphaneden kaldırılsın mı?', 'Remove this document from the library?'),
    'no_docs': ('Henüz belge yok', 'No documents yet'),
    'no_docs_desc': ('AFAD ve Kızılay yayınlarını PDF olarak ekleyin; Türkçe karakter duyarlı tam metin arama ile bulun.', 'Add AFAD and Kızılay publications as PDF; find them with Turkish-aware full-text search.'),
    'kiwix_missing': ('ZIM okuyucu kurulu değil', 'ZIM reader not installed'),
    'no_zim': ('Kurulu ZIM içeriği yok', 'No ZIM content installed'),
    'zim_search_ph': ('Kurulu ZIM içeriklerinde ara', 'Search installed ZIM content'), 'installed_zims': ('Kurulu içerikler', 'Installed content'),
    'catalog_ph': ('Katalogda ara (ör. wikipedia, medicine)', 'Search the catalogue (e.g. wikipedia, medicine)'), 'catalog_load': ('Kataloğu getir', 'Load catalogue'),
    'catalog_note': ('Katalog Kiwix’in resmi OPDS sunucusundan alınır (internet gerekir). İndirilen her dosya SHA-256 ile doğrulanır.', 'The catalogue comes from Kiwix’s official OPDS server (needs internet). Every downloaded file is verified with SHA-256.'),
    'articles': ('madde', 'articles'), 'more': ('Daha fazla', 'More'),
    'no_bookmarks': ('Yer imi yok', 'No bookmarks'), 'no_bookmarks_desc': ('ZIM okuyucuda “Yer imi” düğmesiyle sayfa kaydedin.', 'Save pages with the “Bookmark” button in the ZIM reader.'),
})

# ----------------------------------------------------------------- Harita
add('map', {
    'aria': ('Çevrimdışı harita', 'Offline map'), 'search_ph': ('Yer, adres, toplanma alanı veya koordinat ara', 'Search place, assembly area or coordinates'),
    'search_hint': ('Enter’a basarak arayın. Koordinat da girebilirsiniz: 39.92, 32.85', 'Press Enter to search. You can also enter coordinates: 39.92, 32.85'),
    'my_location': ('Konumum', 'My location'), 'pick_on_map': ('Haritadan seç', 'Pick on map'),
    'no_location': ('Konum ayarlanmadı', 'Location not set'), 'coords': ('Koordinat', 'Coordinates'),
    'saved_places': ('Kayıtlı yerler', 'Saved places'),
    'set_hint': ('Tıklayın, sonra haritada yeri seçin', 'Click, then pick the place on the map'),
    'not_set': ('ayarlı değil', 'not set'), 'custom_name': ('Yeni nokta adı', 'New point name'),
    'pick_now': ('Haritada bir noktaya tıklayın.', 'Click a point on the map.'), 'basemap': ('Altlık harita', 'Base map'), 'layers': ('Katmanlar', 'Layers'),
    'layer_zoom_note': ('Toplanma alanları yakınlaştırma 8+, sağlık noktaları 9+ düzeyinde görünür.', 'Assembly areas appear at zoom 8+, health facilities at 9+.'),
    'no_map': ('Çevrimdışı harita kurulu değil', 'No offline map installed'),
    'no_map_desc': ('Paket Yöneticisi’nden dünya, Türkiye veya il haritası indirin. Katmanlar (toplanma, deprem, fay) haritasız da görünür.', 'Download a world, Türkiye or province map from the Package Manager. Layers (assembly, quakes, faults) are visible even without a map.'),
    'get_map': ('Harita indir', 'Get a map'), 'point': ('Seçilen nokta', 'Selected point'),
    'distance_line': ('Konumunuzdan {d} · yön {b}° ({dir})', '{d} from you · bearing {b}° ({dir})'),
    'set_location_for_distance': ('Mesafe ve yön için konumunuzu ayarlayın.', 'Set your location to see distance and bearing.'),
    'kind.home': ('Ev', 'Home'), 'kind.work': ('İş', 'Work'), 'kind.school': ('Okul', 'School'), 'kind.custom': ('Nokta', 'Point'),
    'kind.city': ('Şehir', 'City'), 'kind.town': ('İlçe / kasaba', 'Town'), 'kind.village': ('Köy', 'Village'), 'kind.neighbourhood': ('Mahalle / semt', 'Neighbourhood'),
    'kind.province': ('İl', 'Province'), 'kind.coord': ('Koordinat', 'Coordinates'), 'kind.assembly': ('Toplanma alanı', 'Assembly area'), 'kind.marker': ('Kayıtlı nokta', 'Saved point'), 'kind.place': ('Yer', 'Place'),
    'layer.assembly': ('Toplanma alanları', 'Assembly areas'), 'layer.hospital': ('Hastane / sağlık merkezi', 'Hospitals / clinics'), 'layer.pharmacy': ('Eczaneler', 'Pharmacies'),
    'layer.blood': ('Kan merkezleri', 'Blood centres'), 'layer.shelters': ('Geçici barınma adayları', 'Temporary shelter candidates'), 'layer.faults': ('Aktif faylar', 'Active faults'),
    'layer.quakes': ('Depremler', 'Earthquakes'), 'layer.markers': ('Kayıtlı noktalar', 'Saved points'),
})

# ----------------------------------------------------------------- Yapay zekâ
add('ai', {
    'title': ('Yapay Zekâ', 'AI Assistant'), 'subtitle': ('Bu bilgisayarda, internetsiz çalışan yapay zekâ', 'AI that runs on this computer, without internet'),
    'warning': ("Yapay zekâ hata yapabilir. Hayati durumlarda 112'yi arayın ve resmi kaynakları kontrol edin.", 'AI can make mistakes. In life-threatening situations call 112 and check official sources.'),
    'tab.chat': ('Sohbet', 'Chat'), 'tab.models': ('Modeller', 'Models'),
    'hardware': ('Donanım', 'Hardware'), 'cpu': ('İşlemci', 'CPU'),
    'no_gpu': ('Ayrık ekran kartı bulunamadı', 'No discrete graphics card found'), 'disk_free': ('Boş disk', 'Free disk'), 'scanning': ('Donanım taranıyor…', 'Scanning hardware…'),
    'recommended': ('Önerilen model', 'Recommended model'), 'pull': ('Modeli indir', 'Download model'),
    'engine': ('Yapay zekâ motoru', 'AI engine'), 'engine_ready': ('Kurulu', 'Installed'),
    'engine_missing': ('Yapay zekâ, uygulamanın içinde çalışan llama.cpp motoruyla (≈40 MB, MIT lisanslı) çalışır. Ayrı bir program kurulmaz; motor resmi GitHub sürümünden indirilir ve SHA-256 ile doğrulanır.', 'The AI runs on the llama.cpp engine inside the app (≈40 MB, MIT licence). No separate program is installed; the engine is downloaded from the official GitHub release and verified with SHA-256.'),
    'engine_install': ('Motoru indir ve kur', 'Download and install engine'), 'engine_downloading': ('Yapay zekâ motoru indiriliyor…', 'Downloading the AI engine…'),
    'loaded_model': ('Bellekteki model: {m}', 'Model in memory: {m}'), 'on_gpu': ('Ekran kartı: {g}', 'Graphics card: {g}'), 'layers_gpu': ('{n} katman ekran kartında', '{n} layers on the GPU'),
    'on_cpu': ('İşlemci (CPU) üzerinde çalışıyor', 'Running on the processor (CPU)'), 'unload': ('Modeli bellekten çıkar', 'Unload model from memory'),
    'idle_note': ('Model ilk soruda belleğe yüklenir ve 20 dakika kullanılmazsa kendiliğinden çıkarılır.', 'The model is loaded into memory on the first question and unloaded automatically after 20 minutes of inactivity.'),
    'installed_models': ('Kurulu modeller', 'Installed models'), 'default_model': ('Seçili', 'Selected'), 'model': ('Model', 'Model'),
    'no_models': ('Henüz model yok. Aşağıdan önerilen bir modeli indirin ya da Hugging Face\'te arayın.', 'No models yet. Download a recommended model below or search Hugging Face.'),
    'setup_needed': ('Sohbet için önce yapay zekâ motorunu ve bir modeli indirin.', 'To chat, first download the AI engine and a model.'),
    'ready_hint': ('Yapay zekâ hazır. "Sohbet" sekmesinden soru sorabilirsiniz.', 'The AI is ready. Ask questions in the "Chat" tab.'),
    'confirm_delete_model': ('{m} modeli silinsin mi?', 'Delete model {m}?'), 'model_deleted': ('{m} silindi', '{m} deleted'),
    'model_downloading': ('{m} indiriliyor', 'Downloading {m}'),
    'catalog': ('Önerilen modeller', 'Recommended models'),
    'catalog_desc': ('Türkçeyi iyi bilen, tek dosyalı modeller. Renkli etiket bu bilgisayarda nasıl çalışacağını gösterir.', 'Single-file models that handle Turkish well. The coloured label shows how each will run on this computer.'),
    'fit.gpu': ('Ekran kartında hızlı', 'Fast on GPU'), 'fit.ram': ('Çalışır, daha yavaş', 'Runs, slower'), 'fit.tight': ('Sınırda, yavaş olabilir', 'Borderline, may be slow'), 'fit.no': ('Bu bilgisayar için büyük', 'Too large for this computer'),
    'hf_title': ("Hugging Face'te model ara", 'Search models on Hugging Face'),
    'hf_desc': ('Binlerce açık modelden istediğinizi bulun (ör. "gemma", "qwen", "llama", "mistral"). Yalnızca GGUF biçimindeki tek dosyalı modeller indirilebilir; dosya SHA-256 ile doğrulanır.', 'Find any of thousands of open models (e.g. "gemma", "qwen", "llama", "mistral"). Only single-file GGUF models can be downloaded; files are verified with SHA-256.'),
    'hf_ph': ('Model adı yazın', 'Type a model name'), 'hf_none': ('Sonuç bulunamadı.', 'No results.'), 'hf_no_files': ('Bu depoda indirilebilir GGUF dosyası yok.', 'This repository has no downloadable GGUF file.'),
    'hf_gated': ("Bu model Hugging Face'te hesapla erişim onayı istiyor; uygulama içinden indirilemez.", 'This model requires account approval on Hugging Face and cannot be downloaded from the app.'),
    'hf_split': ('Parçalı (çok dosyalı) modeller desteklenmiyor', 'Split (multi-file) models are not supported'), 'hf_split_short': ('parçalı', 'split'),
    'ollama_found': ('Ollama ile indirilmiş modeller bulundu', 'Models downloaded with Ollama were found'),
    'ollama_found_desc': ("Bu modeller yeniden indirilmeden uygulamaya kopyalanabilir. Aktardıktan sonra Ollama'yı kaldırabilirsiniz.", 'These models can be copied into the app without downloading again. You can uninstall Ollama afterwards.'),
    'import': ('Uygulamaya aktar', 'Import into app'), 'importing': ('{m} aktarılıyor', 'Importing {m}'),
    'local_note': ('Sorular ve cevaplar bilgisayarınızdan çıkmaz. Modeller veri klasörünüzde (ai_models) saklanır.', 'Questions and answers never leave your computer. Models are stored in your data folder (ai_models).'),
    'chats': ('Sohbetler', 'Chats'), 'new_chat': ('Yeni sohbet', 'New chat'), 'untitled': ('Yeni sohbet', 'New chat'), 'no_chats': ('Henüz sohbet yok', 'No chats yet'),
    'mode.label': ('Yanıt kipi', 'Answer mode'), 'mode.general': ('Genel sohbet', 'General chat'), 'mode.sources': ('Verilerimle', 'With my data'),
    'mode.general_desc': ('Model kendi bilgisiyle her konuda yanıt verir (internet gerekmez).', 'The model answers on any topic from its own knowledge (no internet needed).'),
    'mode.sources_desc': ('Önce indirdiğiniz kütüphane, rehber ve ZIM içeriklerinde arar, kaynak gösterir; bulamazsa genel bilgiyle yanıtladığını belirtir.', 'Searches your downloaded library, guide and ZIM content first and cites sources; if nothing is found it says it is answering from general knowledge.'),
    'think': ('Düşünerek yanıtla', 'Think before answering'), 'think_desc': ('Destekleyen modellerde daha dikkatli ama daha yavaş yanıt', 'More careful but slower answers on models that support it'),
    'empty_general': ('Aklınıza gelen her şeyi sorabilirsiniz. Yanıtlar bu bilgisayarda üretilir.', 'Ask anything. Answers are generated on this computer.'),
    'empty_sources': ('İndirdiğiniz verilerle ilgili bir soru sorun. Cevapların altında kullanılan kaynaklar ve ilgili pasajlar gösterilir.', 'Ask a question about your downloaded data. Sources and relevant passages are shown under each answer.'),
    'need_model': ('Önce bir model indirin ya da seçin.', 'Download or select a model first.'),
    'stage.sources': ('İndirilen verilerde aranıyor…', 'Searching your downloaded data…'),
    'stage.loading': ('Model belleğe yükleniyor… {s} sn', 'Loading the model into memory… {s} s'),
    'stage.waiting': ('Model soruyu okuyor…', 'The model is reading the question…'),
    'stage.thinking': ('Düşünüyor…', 'Thinking…'), 'stage.writing': ('Yazıyor…', 'Writing…'),
    'loading_hint': ('İlk soruda model diskten okunur; boyutuna göre 5–60 saniye sürebilir. Sonraki sorular hemen yanıtlanır.', 'On the first question the model is read from disk; this can take 5–60 seconds depending on its size. Later questions are answered right away.'),
    'sec': ('sn', 's'), 'reasoning': ('Düşünme süreci', 'Reasoning'), 'chars': ('karakter', 'characters'),
    'stats': ('{n} token · {tps} token/sn · {s} sn', '{n} tokens · {tps} tokens/s · {s} s'), 'stopped': ('durduruldu', 'stopped'),
    'sources': ('Kaynaklar', 'Sources'), 'no_sources': ('İndirilen verilerde bu soruyla ilgili kaynak bulunamadı.', 'No source for this question was found in your downloaded data.'),
    'ask_general': ('Genel sohbette sor', 'Ask in general chat'),
    'show_passage': ('Pasajı göster', 'Show passage'), 'use_zim': ('ZIM içeriklerini kullan', 'Use ZIM content'), 'use_vault': ('Belge Kasasını kullan', 'Use Document Vault'),
    'always_guide': ('Rehber ve kütüphane her zaman aranır', 'Guide and library are always searched'),
    'input_ph': ('Mesajınızı yazın (Enter: gönder, Shift+Enter: yeni satır)', 'Type your message (Enter: send, Shift+Enter: new line)'),
    'send': ('Gönder', 'Send'), 'stop': ('Durdur', 'Stop'),
    'src.guide': ('Rehber', 'Guide'), 'src.library': ('Kütüphane', 'Library'), 'src.zim': ('ZIM', 'ZIM'), 'src.vault': ('Kasa', 'Vault'),
    'reason_gpu_xl': ('{vram} GB ekran belleği ve {ram} GB RAM büyük bir modeli akıcı çalıştırmaya yeter.', '{vram} GB of GPU memory and {ram} GB RAM are enough to run a large model smoothly.'),
    'reason_gpu_large': ('Güçlü ekran kartı / birleşik bellek ve {ram} GB RAM ile 12B model iyi bir hız-kalite dengesi sunar.', 'A strong graphics card / unified memory and {ram} GB RAM give a good speed/quality balance with a 12B model.'),
    'reason_gpu_mid': ('{vram} GB ekran belleğine 9B model tamamen sığar: hızlı ve Türkçe yanıt kalitesi yüksek.', 'A 9B model fits entirely in {vram} GB of GPU memory: fast, with high-quality answers.'),
    'reason_ram16': ('{ram} GB RAM ile 4B sınıfı model akıcı çalışır.', 'With {ram} GB RAM a 4B-class model runs smoothly.'),
    'reason_ram8': ('{ram} GB RAM için 2B model önerilir; daha büyük modeller sistemi yavaşlatır.', 'With {ram} GB RAM a 2B model is recommended; larger models would slow the system down.'),
    'reason_low': ('{ram} GB RAM düşük; en küçük model önerilir. Cevaplar kısa ve sınırlı olabilir.', '{ram} GB RAM is low; the smallest model is recommended. Answers may be short and limited.'),
    'model_tiny': ('çok hafif, temel cevaplar', 'very light, basic answers'), 'model_small': ('hafif, 8 GB RAM için', 'light, for 8 GB RAM'),
    'model_medium': ('dengeli, 16 GB RAM için', 'balanced, for 16 GB RAM'), 'model_large': ('güçlü, 8 GB+ ekran kartı için', 'strong, for an 8 GB+ graphics card'),
    'model_xl': ('en iyi kalite, 32 GB RAM ve güçlü ekran kartı', 'best quality, 32 GB RAM and a strong graphics card'),
})
S['ai.suggest_general'] = (['Bana basit bir ekmek tarifi ver', 'Bu metni İngilizceye çevir: "Güvendeyim, merak etmeyin."', 'Çocuklara depremi korkutmadan nasıl anlatırım?'],
                           ['Give me a simple bread recipe', 'Translate to Turkish: "I am safe, do not worry."', 'How can I explain earthquakes to children without scaring them?'])
S['ai.suggest_tr'] = (['Deprem anında ne yapmalıyım?', 'Su nasıl arıtılır?', 'Enkaz altında kalırsam nasıl yardım isterim?'],
                      ['What should I do during an earthquake?', 'How do I purify water?', 'How do I call for help if trapped under debris?'])
S['ai.suggest_world'] = (['Temel yaşam desteği adımları nelerdir?', 'Elektrik kesintisinde yiyecekleri nasıl korurum?', 'Hipotermi belirtileri nelerdir?'],
                         ['What are the steps of basic life support?', 'How do I keep food safe during a power cut?', 'What are the signs of hypothermia?'])

# ----------------------------------------------------------------- Araçlar
add('tools', {
    'title': ('Acil Durum Araçları', 'Emergency Tools'), 'subtitle': ('İnternetsiz çalışan pratik araçlar', 'Practical tools that work without internet'),
})
TOOLS = {
    'bag': (('Acil durum çantası', 'Emergency bag'), ('AFAD önerilerine göre kontrol listesi; işaretleriniz saklanır.', 'Checklist based on AFAD recommendations; your ticks are saved.')),
    'family': (('Aile afet planı', 'Family emergency plan'), ('Buluşma noktaları ve iletişim bilgileri; cüzdan kartı olarak yazdırın.', 'Meeting points and contacts; print it as a wallet card.')),
    'water': (('Su ve gıda hesaplayıcı', 'Water & food calculator'), ('Kişi ve gün sayısına göre gereken su ve kalori.', 'Water and calories needed by number of people and days.')),
    'firstaid': (('İlk yardım hızlı rehberi', 'First aid quick guide'), ('Kaynaklı, adım adım temel ilk yardım.', 'Step-by-step basic first aid with sources.')),
    'numbers': (('Acil numaralar', 'Emergency numbers'), ('Türkiye ve dünya acil çağrı numaraları.', 'Emergency numbers for Türkiye and the world.')),
    'flash': (('Fener / SOS', 'Flashlight / SOS'), ('Tam ekran ışık, SOS ve Mors sinyali.', 'Full-screen light, SOS and Morse signals.')),
    'morse': (('Mors çevirici', 'Morse translator'), ('Metin ↔ Mors; ışıkla gönderme.', 'Text ↔ Morse; send with light.')),
    'safe': (('“Güvendeyim” mesajı', '“I am safe” message'), ('Yakınlarınıza kısa durum mesajı hazırlayın.', 'Prepare a short status message for your loved ones.')),
    'radio': (('Telsiz ve Meshtastic', 'Radio & Meshtastic'), ('Frekanslar, kanallar ve iletişim kuralları.', 'Frequencies, channels and radio etiquette.')),
    'units': (('Birim dönüştürücü', 'Unit converter'), ('Uzunluk, kütle, hacim, sıcaklık ve daha fazlası.', 'Length, mass, volume, temperature and more.')),
    'sun': (('Gün doğumu / batımı', 'Sunrise / sunset'), ('Çevrimdışı astronomik hesap.', 'Offline astronomical calculation.')),
    'power': (('Pil ve güç bütçesi', 'Battery & power budget'), ('Powerbank / akü ile cihazlarınız ne kadar dayanır?', 'How long will your power bank / battery last?')),
    'timer': (('Zamanlayıcı ve notlar', 'Timer & notes'), ('Geri sayım (ör. turnike, ilaç) ve hızlı notlar.', 'Countdown (e.g. tourniquet, medication) and quick notes.')),
}
for k, (title, desc) in TOOLS.items():
    S[f'tools.{k}.title'] = title
    S[f'tools.{k}.desc'] = desc
add('tools.bag', {
    'progress': ('{n} / {total} hazır', '{n} / {total} ready'), 'confirm_reset': ('Tüm işaretler kaldırılsın mı?', 'Clear all ticks?'),
    'note': ('Çantanızı 6 ayda bir kontrol edin; su, gıda, ilaç ve pillerin son kullanma tarihlerine bakın.', 'Check your bag every 6 months; look at expiry dates of water, food, medicine and batteries.'),
})
add('tools.family', {
    'print': ('Kartı yazdır', 'Print card'), 'family': ('Aile adı', 'Family name'), 'members': ('Aile bireyleri', 'Family members'),
    'blood': ('Kan grubu', 'Blood type'), 'health': ('Sağlık / ilaç', 'Health / medication'), 'add_member': ('Kişi ekle', 'Add person'),
    'meet_near': ('Evin yakınında buluşma noktası', 'Meeting point near home'), 'meet_near_ph': ('ör. apartman önündeki park', 'e.g. the park in front of the building'),
    'meet_far': ('Mahalle dışında buluşma noktası', 'Meeting point outside the neighbourhood'), 'meet_far_ph': ('ör. ilçe stadyumu girişi', 'e.g. district stadium entrance'),
    'assembly': ('Toplanma alanı', 'Assembly area'), 'out_contact': ('Şehir dışındaki irtibat kişisi', 'Out-of-town contact'),
    'doctor': ('Aile hekimi / hastane', 'Family doctor / hospital'), 'notes': ('Notlar', 'Notes'),
    'privacy': ('Bilgiler yalnızca bu bilgisayarda saklanır.', 'This information is stored only on this computer.'),
    'card_title': ('AİLE AFET PLANI', 'FAMILY EMERGENCY PLAN'),
})
add('tools.water', {
    'adults': ('Yetişkin', 'Adults'), 'children': ('Çocuk', 'Children'), 'infants': ('Bebek', 'Infants'), 'days': ('Gün', 'Days'),
    'pets': ('Evcil hayvan', 'Pets'), 'pet_kg': ('Ortalama hayvan ağırlığı (kg)', 'Average pet weight (kg)'),
    'hot': ('Sıcak hava / emziren anne / hasta (+%50 su)', 'Hot weather / breastfeeding / sick (+50% water)'),
    'stored': ('Elinizdeki su (L)', 'Water you have (L)'), 'need_water': ('Gereken su', 'Water needed'),
    'bottles': ('≈ {n} adet 5 litrelik damacana', '≈ {n} five-litre bottles'), 'need_food': ('Gereken enerji', 'Energy needed'),
    'food_eg': ('≈ {cans} konserve (300 kcal) veya {kg} kg kuru gıda (pirinç, makarna)', '≈ {cans} cans (300 kcal) or {kg} kg dry food (rice, pasta)'),
    'lasts': ('Elinizdeki su yaklaşık {d} gün yeter.', 'Your water lasts about {d} days.'),
    'assumptions': ('Varsayımlar: kişi başı günde 4 L su (içme + temel hijyen, AFAD önerisi), bebek 1 L, evcil hayvan kg başına 60 mL; yetişkin 2000, çocuk 1400, bebek 800 kcal/gün.', 'Assumptions: 4 L of water per person per day (drinking + basic hygiene, AFAD recommendation), infant 1 L, pets 60 mL per kg; adult 2000, child 1400, infant 800 kcal/day.'),
})
add('tools.firstaid', {
    'title': ('İlk yardım konuları', 'First aid topics'),
    'disclaimer': ("Bu rehber eğitimin yerine geçmez. Önce kendi güvenliğinizi sağlayın ve 112'yi arayın. Türk Kızılay veya Sağlık Bakanlığı onaylı ilk yardım eğitimi almanız önerilir.", 'This guide does not replace training. Ensure your own safety first and call 112. Taking accredited first aid training is recommended.'),
    'call': ('Acil durumda 112’yi arayın ve operatörün talimatlarını izleyin.', 'In an emergency call 112 and follow the operator’s instructions.'),
})
add('tools.numbers', {
    'turkey': ('Türkiye', 'Türkiye'), 'world': ('Dünya', 'World'), 'filter': ('Ülke ara', 'Filter countries'), 'country': ('Ülke', 'Country'),
    'call': ('{n} numarasını ara', 'Call {n}'),
})
add('tools.flash', {
    'light': ('Fener', 'Flashlight'), 'sos': ('SOS', 'SOS'), 'morse': ('Mors ışığı', 'Morse light'),
    'light_desc': ('Ekranı tam parlak beyaz/kırmızı ışık yapar', 'Turns the screen into bright white/red light'),
    'sos_desc': ('Uluslararası ··· ––– ··· sinyali', 'International ··· ––– ··· signal'),
    'morse_desc': ('Yazdığınız metni ışıkla gönderin', 'Send your text as light'),
    'speed': ('Hız (WPM)', 'Speed (WPM)'), 'sound': ('Ses', 'Sound'),
    'hint': ('Ekran parlaklığını en yükseğe alın. Kapatmak için Esc.', 'Turn screen brightness to maximum. Press Esc to close.'),
    'note': ('Dizüstü bilgisayar ekranı karanlıkta yüzlerce metreden görülebilir. Pil tüketimini azaltmak için kısa aralıklarla kullanın.', 'A laptop screen can be seen from hundreds of metres in the dark. Use it in short bursts to save battery.'),
})
add('tools.morse', {
    'text': ('Metin', 'Text'), 'code': ('Mors kodu', 'Morse code'), 'swap': ('Yön değiştir', 'Swap direction'),
    'plain': ('Türkçe harfleri sadeleştir (Ç→C, Ş→S …) — karşı taraf Türkçe Mors bilmeyebilir', 'Simplify Turkish letters (Ç→C, Ş→S …) — the receiver may not know Turkish Morse'),
    'dec_hint': ('Harfleri boşlukla, kelimeleri “/” ile ayırın.', 'Separate letters with spaces and words with “/”.'),
    'result': ('Sonuç', 'Result'), 'flash': ('Işıkla gönder', 'Send as light'), 'table': ('Mors alfabesi tablosu', 'Morse alphabet table'),
})
add('tools.safe', {
    'template': ('Şablon', 'Template'), 'name': ('Adınız', 'Your name'), 'place': ('Bulunduğunuz yer', 'Where you are'),
    'people': ('Yanınızdakiler', 'People with you'), 'needs': ('İhtiyaçlar', 'Needs'), 'coords': ('Konum koordinatını ekle', 'Add location coordinates'),
    'preview': ('Mesaj', 'Message'), 'chars': ('{n} karakter (tek SMS: 160 Latin / 70 Türkçe karakterli)', '{n} characters (one SMS: 160 Latin / 70 with Turkish letters)'),
    'tips': ('Afet sonrası şebeke yoğunken arama yerine SMS gönderin; kısa mesajlar daha kolay iletilir. Mesajı birden çok kişiye ve sosyal medyaya aynı anda gönderebilirsiniz.', 'After a disaster networks are congested; send SMS instead of calling — short messages get through more easily. You can send the message to several people at once.'),
})
S['tools.safe.templates'] = ([
    {'title': 'Güvendeyim', 'body': 'GÜVENDEYİM. Ben {name}. Şu an {place} konumundayım. Yanımda: {people}. İhtiyaç: {needs}. ({time})'},
    {'title': 'Yardım lazım', 'body': 'YARDIM LAZIM. Ben {name}, {place}. Yanımda: {people}. Acil ihtiyaç: {needs}. Lütfen 112/AFAD’a bildirin. ({time})'},
    {'title': 'Toplanma alanındayım', 'body': '{name}: Toplanma alanındayım — {place}. Yanımda: {people}. Beni burada bulabilirsiniz. ({time})'},
    {'title': 'Enkaz altındayım', 'body': 'ENKAZ ALTINDAYIM. {name}, {place}. Yanımda: {people}. Durum: {needs}. 112 ve AFAD’a iletin! ({time})'},
], [
    {'title': 'I am safe', 'body': 'I AM SAFE. This is {name}. I am now at {place}. With me: {people}. Needs: {needs}. ({time})'},
    {'title': 'Need help', 'body': 'NEED HELP. This is {name}, {place}. With me: {people}. Urgent need: {needs}. Please inform emergency services. ({time})'},
    {'title': 'At assembly area', 'body': '{name}: I am at the assembly area — {place}. With me: {people}. You can find me here. ({time})'},
    {'title': 'Trapped', 'body': 'TRAPPED UNDER DEBRIS. {name}, {place}. With me: {people}. Condition: {needs}. Tell 112 / rescue teams! ({time})'},
])
add('tools.radio', {
    'legal': ('Amatör bantlarda yayın yapmak için lisans gerekir; lisanssız kişiler yalnızca dinleyebilir. Hayati tehlike anında herhangi bir frekanstan yardım çağrısı yapılabilir.', 'Transmitting on amateur bands requires a licence; unlicensed people may only listen. In life-threatening situations a distress call may be made on any frequency.'),
    'protocol_title': ('Telsiz konuşma kuralları', 'Radio etiquette'),
})
S['tools.radio.protocol'] = ([
    'Konuşmadan önce kanalı birkaç saniye dinleyin.',
    'Düğmeye basın, 1 saniye bekleyin, sonra konuşun.',
    'Önce çağırdığınız istasyonu, sonra kendinizi söyleyin: “Mehmet, burası Ayşe, tamam.”',
    'Kısa ve net konuşun; konum, kişi sayısı ve ihtiyacı söyleyin.',
    'Acil çağrıda “MAYDAY MAYDAY MAYDAY” veya “İmdat” deyin ve diğer konuşmalar sussun.',
], [
    'Listen to the channel for a few seconds before speaking.',
    'Press the button, wait 1 second, then speak.',
    'Say the station you call first, then yourself: “Tom, this is Anna, over.”',
    'Speak briefly and clearly; give location, number of people and need.',
    'For an emergency say “MAYDAY MAYDAY MAYDAY”; other traffic must stop.',
])
add('tools.units', {
    'length': ('Uzunluk', 'Length'), 'mass': ('Kütle', 'Mass'), 'volume': ('Hacim', 'Volume'), 'speed': ('Hız', 'Speed'), 'area': ('Alan', 'Area'),
    'energy': ('Enerji', 'Energy'), 'pressure': ('Basınç', 'Pressure'), 'temperature': ('Sıcaklık', 'Temperature'), 'value': ('Değer', 'Value'), 'from': ('Birim', 'Unit'),
})
add('tools.sun', {
    'custom': ('Elle koordinat', 'Custom coordinates'), 'lat': ('Enlem', 'Latitude'), 'lon': ('Boylam', 'Longitude'), 'date': ('Tarih', 'Date'),
    'sunrise': ('Gün doğumu', 'Sunrise'), 'noon': ('Öğle', 'Solar noon'), 'sunset': ('Gün batımı', 'Sunset'),
    'daylength': ('Gün uzunluğu: {h} sa {m} dk', 'Day length: {h} h {m} min'), 'civil': ('Sivil alacakaranlık: {a} – {b}', 'Civil twilight: {a} – {b}'),
    'polar-day': ('Kutup günü: güneş batmıyor', 'Polar day: the sun does not set'), 'polar-night': ('Kutup gecesi: güneş doğmuyor', 'Polar night: the sun does not rise'),
    'note': ('Saatler bu bilgisayarın saat dilimine ({tz}) göredir. Konum: {lat}, {lon}. NOAA yöntemi, ±1–2 dk.', 'Times are in this computer’s time zone ({tz}). Location: {lat}, {lon}. NOAA method, ±1–2 min.'),
})
add('tools.power', {
    'battery': ('Pil / akü', 'Battery'), 'volts': ('Gerilim (V)', 'Voltage (V)'), 'eff': ('Verim', 'Efficiency'),
    'solar_w': ('Güneş paneli (W)', 'Solar panel (W)'), 'sun_h': ('Günlük tam güneş saati', 'Peak sun hours per day'),
    'volts_hint': ('Powerbank’lerde etiketteki mAh genellikle 3,7 V hücre değeridir; 12 V akü için 12 girin.', 'Power bank mAh ratings are usually at 3.7 V cell voltage; enter 12 for a 12 V battery.'),
    'usable': ('Kullanılabilir enerji', 'Usable energy'), 'daily': ('Günlük tüketim', 'Daily consumption'), 'solar_gain': ('güneşten / gün', 'from solar / day'),
    'sustainable': ('Güneş üretimi tüketimi karşılıyor', 'Solar production covers consumption'), 'lasts': ('≈ {d} gün ({h} saat) dayanır', 'Lasts ≈ {d} days ({h} hours)'),
    'devices': ('Cihazlar', 'Devices'), 'hours': ('Saat / gün', 'Hours / day'),
    'watts_hint': ('Tipik değerler: telefon şarjı 5–10 W, LED lamba 3–10 W, radyo 1–3 W, dizüstü 30–60 W, modem 10 W.', 'Typical values: phone charging 5–10 W, LED lamp 3–10 W, radio 1–3 W, laptop 30–60 W, router 10 W.'),
    'dev_phone': ('Telefon şarjı', 'Phone charging'), 'dev_led': ('LED lamba', 'LED lamp'), 'dev_radio': ('Radyo', 'Radio'),
})
add('tools.timer', {
    'start': ('Başlat', 'Start'), 'pause': ('Duraklat', 'Pause'), 'done': ('Süre doldu!', 'Time is up!'), 'min': ('dk', 'min'),
    'custom': ('Dakika', 'Minutes'), 'notes': ('Notlar', 'Notes'), 'notes_ph': ('ör. Turnike 14:32’de uygulandı; ilaç saatleri…', 'e.g. Tourniquet applied at 14:32; medication times…'),
})

# ----------------------------------------------------------------- Rehber
add('guide', {
    'title': ('Hayatta Kalma Rehberi', 'Survival Guide'), 'subtitle': ('Uygulamaya gömülü, internetsiz çalışan rehber', 'Built-in guide that works without internet'),
    'search_ph': ('Rehberde ara (ör. “su arıtma”, “enkaz”)', 'Search the guide (e.g. “water purification”, “debris”)'), 'topics': ('Konular', 'Topics'),
    'note': ('Rehber AFAD, Türk Kızılay, IFRC ve Sağlık Bakanlığı gibi resmi kaynaklar temel alınarak hazırlanmıştır. Her bölümün sonunda kaynaklar listelenir.', 'The guide is based on official sources such as AFAD, Türk Kızılay, IFRC and the Ministry of Health. Sources are listed at the end of each section.'),
})

# ----------------------------------------------------------------- Kasa
add('vault', {
    'title': ('Belge Kasası', 'Document Vault'), 'subtitle': ('Kimlik, tapu, sağlık raporu gibi belgeler şifreli saklanır', 'Documents such as ID, deeds and medical reports are stored encrypted'),
    'change_pw': ('Şifreyi değiştir', 'Change password'), 'lock': ('Kilitle', 'Lock'), 'locked': ('Kasa kilitli', 'Vault is locked'), 'create': ('Kasa oluştur', 'Create vault'),
    'crypto': ('AES-256-GCM şifreleme, Argon2id anahtar türetme', 'AES-256-GCM encryption, Argon2id key derivation'),
    'password': ('Şifre', 'Password'), 'password_again': ('Şifre (tekrar)', 'Password (again)'), 'new_password': ('Yeni şifre', 'New password'),
    'strength': ('Şifre gücü', 'Password strength'),
    'no_recovery': ('Şifre hiçbir yerde saklanmaz. Unutursanız belgeler kurtarılamaz.', 'The password is stored nowhere. If you forget it the documents cannot be recovered.'),
    'unlock': ('Kilidi aç', 'Unlock'), 'create_btn': ('Kasayı oluştur', 'Create the vault'),
    'pw_short': ('Şifre en az 8 karakter olmalı.', 'The password must be at least 8 characters.'), 'pw_mismatch': ('Şifreler eşleşmiyor.', 'Passwords do not match.'),
    'wrong_pw': ('Şifre yanlış.', 'Wrong password.'), 'pw_changed': ('Şifre değiştirildi.', 'Password changed.'),
    'add_files': ('Belge ekle', 'Add documents'), 'add_note': ('Not ekle', 'Add note'), 'added': ('{n} belge şifrelenerek eklendi.', '{n} documents encrypted and added.'),
    'note_title': ('Not başlığı', 'Note title'), 'note_text': ('Not (ör. sigorta poliçe numaraları, ilaç listesi)', 'Note (e.g. insurance policy numbers, medication list)'),
    'no_preview': ('Bu dosya türü için önizleme yok; dışa aktararak açın.', 'No preview for this file type; export it to open.'),
    'ai': ('YZ', 'AI'), 'ai_hint': ('Kasa açıkken yapay zekâ bu belgeyi kaynak olarak kullanabilsin', 'Allow the AI to use this document as a source while the vault is unlocked'),
    'view': ('Görüntüle', 'View'), 'export': ('Dışa aktar', 'Export'), 'exported': ('Belge dışa aktarıldı (şifresiz).', 'Document exported (unencrypted).'),
    'confirm_remove': ('“{name}” kalıcı olarak silinsin mi?', 'Permanently delete “{name}”?'),
    'empty': ('Kasa boş', 'Vault is empty'), 'empty_desc': ('Önemli belgelerinizin taranmış kopyalarını ekleyin.', 'Add scanned copies of your important documents.'),
    'footer': ('Kasa 15 dakika işlem yapılmazsa otomatik kilitlenir. Belgeler veri klasöründe yalnızca şifreli hâlde durur.', 'The vault locks automatically after 15 minutes of inactivity. Documents are stored only in encrypted form in the data folder.'),
})

# ----------------------------------------------------------------- Türkiye sayfaları
add('assembly', {
    'title': ('Toplanma Alanları', 'Assembly Areas'), 'subtitle': ('AFAD acil durum toplanma alanları: il → ilçe → mahalle', 'AFAD emergency assembly areas: province → district → neighbourhood'),
    'nearest': ('En yakını bul', 'Find nearest'), 'add': ('Elle ekle', 'Add manually'),
    'need_location': ('Önce Harita sayfasında konumunuzu ayarlayın.', 'Set your location on the Map page first.'),
    'none_near': ('Yakınınızda (≈50 km) kayıtlı toplanma alanı bulunamadı.', 'No assembly area recorded near you (≈50 km).'),
    'add_invalid': ('İl, ad ve geçerli koordinat gerekli.', 'Province, name and valid coordinates are required.'),
    'imported': ('{n} kayıt içe aktarıldı.', '{n} records imported.'), 'confirm_delete': ('“{name}” silinsin mi?', 'Delete “{name}”?'),
    'areas': ('alan', 'areas'), 'provinces': ('il', 'provinces'), 'use_my_location': ('Konumumu kullan', 'Use my location'),
    'no_data': ('Toplanma alanı verisi yok', 'No assembly area data'),
    'search_ph': ('Alan adı veya adres', 'Area name or address'), 'user_added': ('elle eklendi', 'added manually'),
    'pick_hint': ('Bir il seçin veya arama yapın.', 'Choose a province or search.'),
    'note': ('AFAD verileri e-Devlet’teki “Acil Toplanma Alanı Sorgulama” hizmetinden derlenmiş açık veri aynasından (RKursatV) alınır. Kapsamı kısmidir: deprem bölgesinde bile Adana’da kayıt yoktur, Osmaniye ve Diyarbakır’da çok azdır; eksik yerler için OpenStreetMap verisini de indirin. Listede görünmemesi alan olmadığı anlamına gelmez, alanlar değişebilir: e-Devlet veya AFAD’dan doğrulayın.', 'AFAD data comes from an open-data mirror (RKursatV) of the e-Devlet “Emergency Assembly Area” service. Coverage is partial: even in the earthquake zone it has no records for Adana and very few for Osmaniye and Diyarbakır, so download the OpenStreetMap data too. An area missing from the list may still exist, and areas may change: verify via e-Devlet or AFAD.'),
})
add('health', {
    'title': ('Sağlık Noktaları', 'Health Facilities'), 'subtitle': ('Hastane, sağlık merkezi, eczane, kan merkezi ve geçici barınma', 'Hospitals, clinics, pharmacies, blood centres and temporary shelters'),
    'tab.health': ('Sağlık', 'Health'), 'tab.shelters': ('Geçici barınma', 'Temporary shelters'), 'tab.contacts': ('İl acil iletişim', 'Provincial contacts'),
    'duty_pharmacy': ('Nöbetçi eczane bilgisi günlük değişir ve çevrimdışı sunulamaz; burada yalnızca eczane konumları vardır. Nöbetçi eczaneyi 112 veya il eczacı odasından doğrulayın.', 'Duty pharmacy information changes daily and cannot be offered offline; only pharmacy locations are shown here. Confirm the duty pharmacy via 112 or the local chamber of pharmacists.'),
    'shelter_note': ('Okul, cami ve spor salonları OSM verisinden “geçici barınma adayı” olarak gösterilir; resmi çadır kent / barınma noktaları için AFAD duyurularını izleyin.', 'Schools, mosques and sports halls from OSM are shown as “temporary shelter candidates”; follow AFAD announcements for official shelters.'),
    'cat.hospital': ('Hastane', 'Hospital'), 'cat.clinic': ('Sağlık merkezi', 'Clinic'), 'cat.pharmacy': ('Eczane', 'Pharmacy'), 'cat.blood': ('Kan merkezi', 'Blood centre'),
    'cat.shelter_school': ('Okul', 'School'), 'cat.shelter_mosque': ('Cami', 'Mosque'), 'cat.shelter_sports': ('Spor salonu / stadyum', 'Sports hall / stadium'),
    'categories': ('Kategoriler', 'Categories'), 'search_ph': ('Ad veya adres', 'Name or address'), 'near_me': ('Yakınımdakiler', 'Near me'),
    'no_data': ('Sağlık noktası verisi yok', 'No health facility data'),
    'pick_hint': ('Bir il seçin, arama yapın veya “Yakınımdakiler”e basın.', 'Choose a province, search or press “Near me”.'),
    'import_desc': ('Sağlık Bakanlığı veya il sağlık müdürlüğü listelerini CSV olarak içe aktarın (sütunlar: ad, il, ilçe, adres, telefon, enlem, boylam).', 'Import Ministry of Health or provincial lists as CSV (columns: name, province, district, address, phone, latitude, longitude).'),
    'contacts_desc': ('Valilik, AFAD il müdürlüğü, belediye ve hastane gibi il acil iletişim bilgilerinizi kaydedin; çevrimdışı erişilebilir.', 'Save provincial emergency contacts such as the governorship, AFAD office, municipality and hospital; available offline.'),
    'contact_name': ('Kurum adı', 'Organisation'), 'no_contacts': ('Kayıtlı iletişim bilgisi yok.', 'No contacts saved.'),
})
add('quakes', {
    'title': ('Depremler ve Fay Hatları', 'Earthquakes & Faults'), 'subtitle': ('Son depremler (önbellekli) ve aktif fay hatları', 'Recent earthquakes (cached) and active faults'),
    'refresh': ('Listeyi güncelle', 'Update list'), 'on_map': ('Haritada göster', 'Show on map'), 'updated_at': ('Güncelleme', 'Updated'), 'never': ('hiç güncellenmedi', 'never updated'),
    'sources_note': ('Kaynaklar: Kandilli Rasathanesi, AFAD, EMSC, USGS', 'Sources: Kandilli Observatory, AFAD, EMSC, USGS'),
    'refreshed': ('{n} deprem kaydı güncellendi.', '{n} earthquake records updated.'),
    'min_mag': ('En küçük büyüklük', 'Minimum magnitude'), 'only_tr': ('Yalnızca Türkiye ve çevresi', 'Türkiye and surroundings only'),
    'depth': ('Derinlik', 'Depth'), 'from_you': ('size {d} km', '{d} km from you'),
    'min_ago': ('{n} dk önce', '{n} min ago'), 'h_ago': ('{n} sa önce', '{n} h ago'), 'd_ago': ('{n} gün önce', '{n} days ago'),
    'empty': ('Önbellekte deprem kaydı yok', 'No earthquakes in cache'), 'empty_desc': ('İnternet varken “Listeyi güncelle”ye basın; liste çevrimdışıyken de görünür.', 'Press “Update list” while online; the list stays available offline.'),
    'faults_title': ('Aktif fay hatları', 'Active faults'), 'faults_loaded': ('{n} fay parçası yüklü; haritada “Aktif faylar” katmanında görünür.', '{n} fault segments loaded; shown in the “Active faults” map layer.'),
    'faults_missing': ('Fay verisi kurulu değil.', 'Fault data is not installed.'),
    'faults_license': ('Kaynak: GEM Global Active Faults Database (CC BY-SA 4.0). MTA Diri Fay Haritası verileri yeniden dağıtım lisansı açık olmadığı için uygulamaya dahil edilmemiştir; resmi harita için MTA’nın web sitesine bakın.', 'Source: GEM Global Active Faults Database (CC BY-SA 4.0). MTA active fault map data is not included because its redistribution licence is not open; see the MTA website for the official map.'),
    'risk_title': ('Mahalle risk bilgisi', 'Neighbourhood risk information'),
    'risk_desc': ('Belediyelerin açık veri portallarından (ör. İBB) indirdiğiniz mahalle risk CSV dosyalarını içe aktarıp arayabilirsiniz.', 'Import and search neighbourhood risk CSV files from municipal open-data portals (e.g. Istanbul IBB).'),
    'risk_ph': ('Mahalle adı', 'Neighbourhood name'), 'risk_none': ('Bu mahalle için kayıt yok.', 'No record for this neighbourhood.'),
    'disclaimer': ('Deprem bilgileri kaynaklardan otomatik alınır ve sonradan revize edilebilir. Resmi bilgi için AFAD ve Kandilli’yi takip edin.', 'Earthquake data is fetched automatically from the sources and may be revised. Follow AFAD and Kandilli for official information.'),
})


# ---- Sürüm 1.1: sayfa içi indirme, bildirimler, il haritası, yer imleri
add('common', {
    'no_match': ('Eşleşme yok', 'No match'), 'type_to_search': ('Yazarak arayın…', 'Type to search…'),
    'confirm_delete': ('Bu kayıt silinsin mi?', 'Delete this entry?'),
})
add('pkg', {
    'removed': ('İçerik kaldırıldı.', 'Content removed.'), 'retry': ('Yeniden dene', 'Retry'),
    'panel_title': ('Bu bölüm için indirilebilir veriler', 'Downloadable data for this section'),
    'panel_for_page': ('Bu sayfanın verilerini buradan indirin', 'Download this page’s data here'),
    'panel_update': ('Veri paketleri (güncelle / kaldır)', 'Data packages (update / remove)'),
    'panel_show': ('göster', 'show'), 'open_manager': ('Tüm paketler', 'All packages'),
    'download_all': ('Tümünü indir ({n} paket, ≈ {size})', 'Download all ({n} packages, ≈ {size})'),
    'profile_complete': ('Bu profildeki tüm paketler zaten kurulu.', 'All packages in this profile are already installed.'),
    'profiles': ('Hazır profiller', 'Profiles'),
    'province_started': ('{name} il haritası indirme kuyruğuna eklendi. İlerlemeyi bu kartta görebilirsiniz.', '{name} province map queued. Progress is shown on this card.'),
    'province_map_desc2': ('Seçtiğiniz ilin haritası dünya haritasından kesilerek indirilir. Gereken harita aracı (go-pmtiles) otomatik kurulur.', 'The map of the chosen province is cut from the world map and downloaded. The required map tool (go-pmtiles) is installed automatically.'),
    'province_ph': ('İl adı yazın (ör. İzmir)', 'Type a province (e.g. İzmir)'),
    'detail_level': ('Ayrıntı düzeyi – ne kadar yakınlaştırınca ne görürsünüz?', 'Detail level – what you see when you zoom in'),
    'z12_title': ('Genel', 'Overview'),
    'z12_desc': ('İl ve ilçe merkezleri, ana yollar, göller ve ormanlar. Sokaklar ve sokak adları yok.', 'Province and district centres, main roads, lakes and forests. No streets or street names.'),
    'z12_rel': ('En küçük dosya', 'Smallest file'),
    'z14_title': ('Mahalle', 'Neighbourhood'),
    'z14_desc': ('Mahalleler, cadde ve sokakların çoğu, önemli binalar. Şehir içinde yön bulmaya yeterli.', 'Neighbourhoods, most streets and key buildings. Enough to find your way in town.'),
    'z14_rel': ('Orta boy (önerilen)', 'Medium (recommended)'),
    'z15_title': ('Sokak (en detaylı)', 'Street (most detailed)'),
    'z15_desc': ('Tüm sokaklar ve adları, bina şekilleri, patikalar. Toplanma alanına giden yolu bulmak için en iyisi.', 'Every street and its name, building outlines and footpaths. Best for finding the way to an assembly area.'),
    'z15_rel': ('En büyük dosya', 'Largest file'),
    'province_installed': ('{name} il haritası kurulu', '{name} province map installed'),
    'province_tool_note': ('İndirme arka planda sürer; uygulamayı kullanmaya devam edebilirsiniz.', 'The download runs in the background; you can keep using the app.'),
    'province_pick': ('Önce bir il seçin.', 'Choose a province first.'),
    'province_redownload': ('Yeniden indir', 'Download again'),
    'download_province': ('İl haritasını indir', 'Download province map'),
})
add('health', {
    'no_data_inline': ('Bu bölümün verisi henüz indirilmedi. Aşağıdan tek tıkla indirebilir ya da Sağlık Bakanlığı CSV dosyasını içe aktarabilirsiniz.', 'This section’s data has not been downloaded yet. Download it below with one click or import a Ministry of Health CSV file.'),
})
add('assembly', {
    'no_data_inline': ('Toplanma alanı verisi henüz indirilmedi. Aşağıdan tek tıkla indirebilir, dosyadan içe aktarabilir veya elle ekleyebilirsiniz.', 'No assembly area data yet. Download it below with one click, import a file or add one manually.'),
})
add('map', {
    'get_map_short': ('Harita indir', 'Get maps'),
    'ready_maps': ('Hazır harita paketleri', 'Ready-made map packages'),
    'ready_maps_desc': ('Tüm ülke, bölge veya dünya haritaları. İndirme bitince harita kendiliğinden görünür.', 'Country, region or world maps. The map appears automatically when the download finishes.'),
})
add('lib', {
    'tab.zim': ('İndirilen içerikler', 'Downloaded content'),
    'bookmark_removed': ('Yer imi kaldırıldı.', 'Bookmark removed.'), 'bookmark_remove': ('Yer imini kaldır', 'Remove bookmark'),
    'zim_inline_desc': ('Wikipedia, sözlük ve kitap gibi içerikleri aşağıdan tek tıkla indirin; okuyucu (kiwix-serve) gerekirse otomatik kurulur.', 'Download content such as Wikipedia, dictionaries and books below with one click; the reader (kiwix-serve) is installed automatically if needed.'),
    'browse_catalog': ('Tüm Kiwix kataloğunda ara', 'Browse the full Kiwix catalogue'),
    'recommended_zims': ('Önerilen çevrimdışı içerikler', 'Recommended offline content'),
})
add('dash', {
    'confirm_basic': ('Temel profildeki {n} paket (≈ {size}) indirilecek. Başlatılsın mı?', '{n} packages from the Basic profile (≈ {size}) will be downloaded. Start?'),
})


add('tools.numbers', {'call_short': ('Ara', 'Call')})
add('health', {'contact_need': ('İl ve kurum adı gerekli.', 'Province and name are required.')})

add('lib', {
    'reader_failed': ('ZIM okuyucu açılamadı', 'The ZIM reader could not start'),
    'reader_starting': ('ZIM okuyucu başlatılıyor…', 'Starting the ZIM reader…'),
    'reader_ok': ('ZIM okuyucu çalışıyor.', 'The ZIM reader is running.'),
})

add('lib', {'print_interactive': ('Bu etkileşimli sayfa PDF olarak kaydedilemiyor; sayfadaki yazdır seçeneğini veya Ctrl+P kısayolunu deneyin.', 'This interactive page cannot be saved as PDF here; try the page’s own print option or Ctrl+P.')})

add('map', {'all_maps': ('Tüm haritalar ({n}, birleşik)', 'All maps ({n}, combined)')})

add('tasks', {'provinces_done': ('{n} / {total} il', '{n} / {total} provinces')})

add('auto', {
    'setting': ('Verileri kendiliğinden güncelle', 'Update data automatically'),
    'setting_desc': ('İnternet varken: depremler açılışta ve her 10 dakikada bir yenilenir; 30 günden eski küçük veri paketleri (≤150 MB) günde bir kez denetlenip güncellenir. Harita ve ZIM gibi büyük paketler için yalnızca bildirim gösterilir.', 'When online: earthquakes refresh at start-up and every 10 minutes; small data packages (≤150 MB) older than 30 days are checked daily and updated. For large packages such as maps and ZIM only a notification is shown.'),
    'big_quake': ('Yeni deprem: M{mag} – {place}', 'New earthquake: M{mag} – {place}'),
    'show': ('Göster', 'Show'),
    'datasets_updating': ('{n} veri paketi arka planda güncelleniyor.', '{n} data packages are updating in the background.'),
    'big_updates': ('{n} içerik için güncelleme var (≈ {size}).', 'Updates available for {n} items (≈ {size}).'),
    'open_packages': ('Paketleri aç', 'Open packages'),
    'quakes_auto': ('Her 10 dk kendiliğinden güncellenir', 'Updates automatically every 10 min'),
})

add('common', {'on': ('Açık', 'On'), 'off': ('Kapalı', 'Off')})

add('common', {'copy_failed': ('Kopyalanamadı', 'Could not copy')})

add('win', {'minimize': ('Simge durumuna küçült', 'Minimize'), 'maximize': ('Ekranı kapla', 'Maximize'), 'restore': ('Önceki boyuta getir', 'Restore down'), 'close': ('Kapat', 'Close')})


# ---- 1.4: veri klasöründen içe aktarma, çıktı/PDF, kayıtlı yer yönetimi
add('common', {'undo': ('Geri al', 'Undo'), 'edit': ('Düzenle', 'Edit')})

add('import', {
    'n_map': ('{n} harita', '{n} maps'), 'n_zim': ('{n} kütüphane içeriği (ZIM)', '{n} library items (ZIM)'),
    'n_pack': ('{n} veri paketi', '{n} data packs'), 'n_library': ('{n} belge', '{n} documents'),
    'done': ('Veri klasöründen eklendi: {what}', 'Added from the data folder: {what}'),
    'nothing_new': ('Klasörde eklenecek yeni dosya bulunamadı.', 'No new files found in the folder.'),
    'title.zim': ('ZIM içeriği içe aktar', 'Import ZIM content'),
    'title.map': ('Harita içe aktar', 'Import map'),
    'title.pack': ('Veri paketi (SQLite) içe aktar', 'Import data pack (SQLite)'),
    'title.library': ('Belge içe aktar (PDF / Markdown / TXT)', 'Import documents (PDF / Markdown / TXT)'),
    'from_folder': ('Veri klasöründeki {dir} klasöründe bulunan dosyalar', 'Files found in the {dir} folder of the data folder'),
    'scanning': ('Klasör taranıyor…', 'Scanning folder…'),
    'empty': ('{dir} klasöründe uygun dosya yok.', 'No suitable files in {dir}.'),
    'empty_hint.zim': ('.zim dosyalarını bu klasöre kopyalayın ya da aşağıdan başka bir yerden seçin.', 'Copy .zim files into this folder or pick them from elsewhere below.'),
    'empty_hint.map': ('.pmtiles harita dosyalarını bu klasöre kopyalayın ya da aşağıdan başka bir yerden seçin.', 'Copy .pmtiles map files into this folder or pick them from elsewhere below.'),
    'empty_hint.pack': ('EG AFET Türkiye veri paketi (.sqlite) dosyasını bu klasöre kopyalayın ya da aşağıdan seçin.', 'Copy an EG AFET Türkiye data pack (.sqlite) into this folder or pick it below.'),
    'empty_hint.library': ('PDF, Markdown veya metin belgelerini bu klasöre kopyalayın ya da aşağıdan seçin.', 'Copy PDF, Markdown or text documents into this folder or pick them below.'),
    'added': ('Eklendi', 'Added'),
    'open_folder': ('Klasörü aç', 'Open folder'),
    'browse': ('Başka yerden seç…', 'Pick from elsewhere…'),
    'add_selected': ('Seçilenleri ekle ({n})', 'Add selected ({n})'),
    'hint.zim': ('Veri klasöründeki zim/ klasörünü tarar; başka yerden .zim dosyası da seçebilirsiniz', 'Scans the zim/ folder; you can also pick a .zim file from elsewhere'),
    'hint.map': ('Veri klasöründeki maps/ klasörünü tarar; başka yerden .pmtiles dosyası da seçebilirsiniz', 'Scans the maps/ folder; you can also pick a .pmtiles file from elsewhere'),
    'hint.library': ('Veri klasöründeki library_tr/ klasöründeki belgeleri kütüphaneye ekler', 'Adds documents from the library_tr/ folder to the library'),
    'library_btn': ('Belge içe aktar', 'Import documents'),
})

add('print', {
    'print': ('Yazdır', 'Print'), 'pdf': ('PDF kaydet', 'Save PDF'), 'creating': ('PDF hazırlanıyor…', 'Creating PDF…'),
    'print_hint': ('Bu sayfayı yazıcıya gönderir', 'Sends this page to a printer'),
    'pdf_hint': ('Bu sayfayı PDF dosyası olarak kaydeder', 'Saves this page as a PDF file'),
    'saved': ('PDF kaydedildi: {file}', 'PDF saved: {file}'), 'show': ('Klasörde göster', 'Show in folder'),
    'use_dialog': ('Yazdırma penceresinde hedef olarak "PDF olarak kaydet"i seçin.', 'Choose "Save as PDF" as the destination in the print dialog.'),
    'portrait': ('Dikey', 'Portrait'), 'landscape': ('Yatay', 'Landscape'),
    'orientation': ('Sayfa yönü', 'Page orientation'),
    'orientation_hint': ('Yazdırma ve PDF için sayfa yönünü dikey/yatay arasında değiştirir', 'Switches the page orientation for printing and PDF between portrait and landscape'),
})

add('settings.data', {
    'moved': ('Veri klasörü taşındı.', 'Data folder moved.'),
    'use_pick': ('Kullanılacak veri klasörünü seçin', 'Choose the data folder to use'),
    'switched': ('Veri klasörü değiştirildi: {dir}', 'Data folder changed: {dir}'),
    'open': ('Klasörü aç', 'Open folder'), 'open_hint': ('Veri klasörünü dosya gezgininde açar', 'Opens the data folder in the file manager'),
    'scan': ('Klasörü tara', 'Scan folder'), 'scan_hint': ('Klasöre elle konmuş harita, ZIM, veri paketi ve belgeleri bulup ekler', 'Finds and adds maps, ZIM files, data packs and documents placed in the folder'),
    'use_existing': ('Mevcut klasörü kullan', 'Use existing folder'), 'use_hint': ('Başka bir yerdeki (ör. USB bellek) hazır EG AFET veri klasörüne geçer; içindekiler kendiliğinden eklenir', 'Switches to a ready EG AFET data folder elsewhere (e.g. USB stick); its contents are added automatically'),
    'move_hint': ('Tüm verileri yeni konuma kopyalar, ardından eski klasörü siler', 'Copies all data to the new location, then deletes the old folder'),
    'auto_import_note': ('Klasör seçildiğinde, taşındığında ve uygulama her açıldığında maps/, zim/, turkiye/ ve library_tr/ klasörlerindeki yeni dosyalar kendiliğinden içe aktarılır.', 'When the folder is chosen, moved and every time the app starts, new files in maps/, zim/, turkiye/ and library_tr/ are imported automatically.'),
    'contents': ('Klasör içeriği', 'Folder contents'),
    'dir.maps': ('Haritalar', 'Maps'), 'dir.zim': ('Kütüphane içerikleri (ZIM)', 'Library content (ZIM)'),
    'dir.ai_models': ('Yapay zekâ modelleri', 'AI models'), 'dir.turkiye': ('Türkiye veri paketleri', 'Türkiye data packs'),
    'dir.library_tr': ('Türkçe afet kütüphanesi', 'Turkish disaster library'), 'dir.documents': ('Belge kasası (şifreli)', 'Document vault (encrypted)'),
    'dir.db': ('Uygulama veritabanı', 'App database'), 'dir.cache': ('Önbellek ve araçlar', 'Cache and tools'),
    'n_files': ('{n} dosya', '{n} files'), 'import': ('İçe aktar', 'Import'),
    'open_dir': ('{dir} klasörünü aç', 'Open the {dir} folder'),
})

add('wizard', {'existing_note': ('Bu klasörde daha önce indirilmiş harita, ZIM ve veri dosyaları varsa kendiliğinden eklenir.', 'Any maps, ZIM and data files already in this folder are added automatically.')})

add('map', {
    'location_set': ('Konumunuz kaydedildi.', 'Your location was saved.'),
    'coords_invalid': ('Koordinatları "39.92, 32.85" biçiminde girin ya da haritadan seçin.', 'Enter coordinates as "39.92, 32.85" or pick them on the map.'),
    'name_required': ('Noktaya bir ad verin.', 'Give the point a name.'),
    'marker_added': ('"{name}" kaydedildi.', '"{name}" saved.'), 'marker_updated': ('"{name}" güncellendi.', '"{name}" updated.'),
    'marker_removed': ('"{name}" silindi.', '"{name}" deleted.'),
    'new_point': ('Yeni nokta', 'New point'), 'edit_point': ('Noktayı düzenle', 'Edit point'), 'point_kind': ('Nokta türü', 'Point type'),
    'replaces_fixed': ('Kayıtlı {kind} konumunun yerini alır.', 'Replaces the saved {kind} location.'),
    'point_name': ('Ad', 'Name'), 'point_note': ('Not (isteğe bağlı)', 'Note (optional)'), 'point_note_ph': ('ör. kapı kodu, kat, buluşma yeri', 'e.g. door code, floor, meeting spot'),
    'use_my_location': ('Konumum', 'My location'), 'use_center': ('Harita merkezi', 'Map centre'),
    'go_to': ('{name} konumuna git', 'Go to {name}'), 'no_markers': ('Henüz kayıtlı nokta yok. "Yeni nokta" ile ekleyin.', 'No saved points yet. Add one with "New point".'),
    'edit_named': ('{name} noktasını düzenle', 'Edit {name}'), 'remove_named': ('{name} noktasını sil', 'Delete {name}'),
    'panel_hide': ('Paneli gizle', 'Hide panel'), 'panel_show': ('Paneli göster', 'Show panel'),
    'save_here': ('Buraya nokta kaydet', 'Save a point here'),
})

add('app', {
 'backend_missing': ('Bu işlem yalnızca EG AFET masaüstü uygulamasında çalışır.', 'This only works in the EG AFET desktop app.'),
 'data_missing': ('Veri klasörüne ulaşılamıyor: {path}. Klasör bir USB bellekteyse belleği takıp yeniden deneyin ya da Ayarlar → Veri ve Depolama bölümünden başka bir klasör seçin.', 'The data folder cannot be reached: {path}. If it is on a USB drive, plug it in and try again, or choose another folder in Settings → Data and Storage.'),
})
add('common', {
 'removed': ('Kaldırıldı.', 'Removed.'),
 'retry': ('Yeniden dene', 'Try again'),
 'link_copied': ('Bağlantı panoya kopyalandı; tarayıcınıza yapıştırarak açabilirsiniz: {url}', 'The link was copied to the clipboard; paste it into your browser to open it: {url}'),
})
add('vault', {
 'auto_locked': ('15 dakika işlem yapılmadığı için belge kasası kilitlendi.', 'The document vault was locked after 15 minutes without activity.'),
 'note_required': ('Başlık ve metin boş olamaz.', 'The title and the text cannot be empty.'),
 'note_saved': ('Not kasaya eklendi.', 'The note was added to the vault.'),
 'removed': ('"{name}" kasadan silindi.', '"{name}" was deleted from the vault.'),
})
add('tools.sun', {'incomplete': ('Geçerli bir tarih, enlem ve boylam girin.', 'Enter a valid date, latitude and longitude.')})
add('map', {
 'no_results': ('Sonuç bulunamadı.', 'No results found.'),
 'webgl_failed': ('Harita çizilemedi: bu bilgisayarda WebGL kullanılamıyor. Ekran kartı sürücüsünü güncelleyip yeniden deneyin. Kayıtlı yerler ve koordinat araması çalışmaya devam eder.', 'The map could not be drawn: WebGL is not available on this computer. Update the graphics driver and try again. Saved places and coordinate search still work.'),
})
add('lib', {'doc_removed': ('Belge kaldırıldı.', 'The document was removed.')})
add('settings.data', {
 'old_left': ('Veriler yeni konuma taşındı, ancak eski klasör tam silinemedi (bir dosya kullanımda olabilir). Yeni konumu denetledikten sonra eski klasörü elle silebilirsiniz.', 'The data was moved to the new location, but the old folder could not be fully deleted (a file may be in use). After checking the new location you can delete the old folder yourself.'),
 'mirror_invalid': ('Ayna adresi https:// ile başlayan geçerli bir adres olmalı.', 'The mirror must be a valid address starting with https://.'),
 'mirror_exists': ('Bu ayna zaten listede.', 'This mirror is already in the list.'),
})

def nest(lang_idx):
    root = {}
    for key, val in S.items():
        v = val[lang_idx]
        parts = key.split('.')
        cur = root
        for p in parts[:-1]:
            cur = cur.setdefault(p, {})
            if not isinstance(cur, dict):
                raise SystemExit(f'çakışma: {key}')
        if parts[-1] in cur:
            raise SystemExit(f'yinelenen: {key}')
        cur[parts[-1]] = v
    return root

for i, name in enumerate(['tr', 'en']):
    with open(os.path.join(OUT, f'{name}.json'), 'w', encoding='utf-8') as f:
        json.dump(nest(i), f, ensure_ascii=False, indent=1)
        f.write('\n')
print(len(S), 'anahtar yazıldı')
