# Üçüncü taraf lisansları / Third-party notices

EG AFET MIT lisanslıdır. Uygulama aşağıdaki açık kaynak bileşenleri ve açık verileri kullanır. Gömülü olmayan bileşenler yalnızca kullanıcı isteğiyle resmi kaynaklarından indirilir.

EG AFET is MIT-licensed. It uses the following open-source components and open data. Components that are not bundled are downloaded from their official sources only at the user's request.

## Uygulamaya gömülü bileşenler / Bundled components

| Bileşen / Component | Lisans / Licence |
|---|---|
| Tauri, tauri-plugin-dialog, tauri-plugin-opener, @tauri-apps/api | MIT veya Apache-2.0 |
| Svelte 5, Vite | MIT |
| Tailwind CSS | MIT |
| lucide-svelte (Lucide icons) | ISC |
| MapLibre GL JS | BSD-3-Clause |
| pmtiles (Protomaps) | BSD-3-Clause |
| @protomaps/basemaps (stil / style) | BSD-3-Clause |
| Noto Sans glifleri (protomaps/basemaps-assets) | SIL Open Font License 1.1 |
| Harita simgeleri (protomaps/basemaps-assets sprites, tangrams/icons) | MIT |
| Inter (@fontsource-variable/inter) | SIL Open Font License 1.1 |
| marked | MIT |
| SQLite (rusqlite, bundled) | Public domain (SQLite), MIT (rusqlite) |
| reqwest, rustls, tokio, serde, serde_json, url, chrono, anyhow, futures-util | MIT veya Apache-2.0 |
| aes-gcm, argon2, sha2, md-5 (RustCrypto) | MIT veya Apache-2.0 |
| rand, hex, base64, include_dir, encoding_rs, flate2, tar, zip, roxmltree | MIT veya Apache-2.0 (encoding_rs: + BSD-3-Clause/WHATWG) |
| zstd (zstd-rs / libzstd) | MIT / BSD-3-Clause |
| pdf-extract, lopdf | MIT |
| sysinfo | MIT |

## İstek üzerine indirilen programlar / Programs downloaded on request

| Program | Kaynak / Source | Lisans / Licence |
|---|---|---|
| kiwix-serve (kiwix-tools) | download.kiwix.org | GPL-3.0 — GPL nedeniyle uygulamaya gömülmez; ayrı bir program olarak çalıştırılır. Kaynak kodu: github.com/kiwix/kiwix-tools |
| go-pmtiles | github.com/protomaps/go-pmtiles | BSD-3-Clause |
| llama.cpp (llama-server) | github.com/ggml-org/llama.cpp — ilk kullanımda indirilir / downloaded on first use | MIT |
| Yapay zekâ modelleri (Gemma, Qwen vb., GGUF) | huggingface.co (ggml-org, unsloth ve kullanıcının seçtiği depolar) | Her modelin kendi lisansı (Gemma Terms of Use, Apache-2.0 …); lisans indirme ekranında gösterilir |

## Veri kaynakları / Data sources

| Veri / Data | Kaynak / Source | Lisans / Licence |
|---|---|---|
| Harita döşemeleri / Map tiles | OpenStreetMap katkıcıları, Protomaps günlük yapıları | ODbL 1.0 (© OpenStreetMap contributors) |
| Toplanma alanları (deprem bölgesi, kısmi) | AFAD / e-Devlet verilerinden derlenen açık veri aynası: github.com/RKursatV/afad-toplanma-alani-acik-veri | Depodaki lisans; veri sahibi AFAD |
| Toplanma alanı, sağlık noktası, geçici barınma, yerleşim yerleri | OpenStreetMap; HOT (Humanitarian OpenStreetMap Team) HDX dışa aktarımları ve Overpass API | ODbL 1.0 |
| Aktif faylar / Active faults | GEM Global Active Faults Database | CC BY-SA 4.0 |
| Depremler / Earthquakes | Kandilli Rasathanesi (Boğaziçi Ü.), AFAD, EMSC, USGS | Kaynakların kullanım koşulları; USGS: kamu malı |
| İl sınır kutuları, alanları ve sadeleştirilmiş sınırları / Province boxes, areas and simplified shapes (`catalog/provinces.json`, `catalog/province_shapes.json`) | geoBoundaries, gbOpen TUR ADM1 (Runfola vd. 2020) | CC BY-SA 4.0 (kaynak verinin lisansı) |
| ZIM içerikleri / ZIM content | Kiwix (Wikipedia, WikiMed, iFixit, Stack Exchange …) | Her içeriğin kendi lisansı (çoğunlukla CC BY-SA) |

## Notlar / Notes

- MTA Diri Fay Haritası verileri yeniden dağıtım lisansı açık olmadığından uygulamaya dahil edilmemiştir.
- Wikipedia, Kiwix, OpenStreetMap, Hugging Face ve AFAD adları ilgili sahiplerine aittir; EG AFET bu kuruluşlarla bağlantılı değildir.
- MTA active fault map data is not included because its redistribution licence is not open.
- Wikipedia, Kiwix, OpenStreetMap, Hugging Face and AFAD names belong to their respective owners; EG AFET is not affiliated with them.
