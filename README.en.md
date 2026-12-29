# EG AFET

**Download knowledge before an emergency; access it even when the internet and power are down.**

EG AFET combines an offline library (Wikipedia and other ZIM content), offline maps, Türkiye-specific disaster data (assembly areas, health facilities, earthquakes, active faults), a local AI assistant, an encrypted document vault and emergency tools in one desktop application for Windows, Linux and macOS.

> EG AFET does not replace official warning and rescue services. In an emergency, call **112** first.

Türkçe: [README.md](README.md)

## Download and install (Windows)

### [⬇ Download the EG AFET 1.4.1 installer (.exe)](https://github.com/ErdemGns/EG-afet/releases/download/v1.4.1/EG.AFET_1.4.1_x64-setup.exe)

Windows 10/11 (64-bit) · about 6 MB · free · no admin rights needed · [all releases](https://github.com/ErdemGns/EG-afet/releases)

1. Download **`EG.AFET_1.4.1_x64-setup.exe`** from the link above.
2. Double-click the downloaded file.
3. If Windows shows "Windows protected your PC", choose **More info → Run anyway**.
   This can appear because the installer is not digitally signed; only download it from this page.
4. Pick a language (Turkish/English), finish the setup and open **EG AFET** from the Start menu.
5. On first launch pick a data folder (a USB stick or external disk works).
6. While online, download the **Basic** profile in the Package Manager. Downloaded content then works offline.

To verify the file, compare the output of `Get-FileHash <file> -Algorithm SHA256` in PowerShell with the SHA-256 on the [release page](https://github.com/ErdemGns/EG-afet/releases/tag/v1.4.1).

## Features

| Section | What it does |
|---|---|
| **Dashboard** | Installed packages, disk, last update, connection status, readiness score, quick cards (nearest assembly area, 112, guide, earthquakes, flashlight) |
| **Library** | ZIM downloads from the Kiwix OPDS catalog, multi-tab reader, bookmarks, print to PDF; Turkish-aware (ı/i, ş/s…) full-text search over a disaster library (PDF/TXT/MD import) |
| **Map** | MapLibre + PMTiles, offline via the local `egmap://` protocol; world/Türkiye/province maps, layers (assembly, hospital, pharmacy, blood centre, shelter, faults, earthquakes, saved places), manual location, home/work/school, place search (FTS), haversine distance and bearing |
| **AI** | Hardware scan, reasoned model recommendation, built-in llama.cpp engine (no separate program), GGUF model download and search on Hugging Face, general chat plus a "with my data" mode with citations (guide, library, ZIM, optional vault), saved chats |
| **Emergency tools** | Go-bag checklist (AFAD), printable family plan, water/food calculator, first-aid quick guide, emergency numbers, flashlight/SOS/Morse light, Morse translator, “I'm safe” message, radio/Meshtastic guide, unit converter, sunrise/sunset, power budget, timer + notes |
| **Türkiye** | Assembly areas (province → district → neighbourhood, manual add), health facilities and temporary shelters, provincial emergency contacts, earthquakes (Kandilli/AFAD/EMSC/USGS, cached), active faults (GEM), neighbourhood risk data import, survival guide |
| **Vault** | AES-256-GCM + Argon2id, auto-lock, optional AI access |
| **Package manager** | World/Türkiye catalogs, Basic/Standard/Full profiles, disk estimate, pause/resume, HTTP Range resume, SHA-256 verification, concurrency limit, update check |

## Privacy and security

- No account, telemetry or ads. The app never connects to the internet on its own.
- The internet is used only for downloads/updates the user starts, and only to **allow-listed** official domains. Redirects are followed only over HTTPS and within the allow-list.
- Every download is verified with SHA-256 (or the MD5 published by the source); unverified files are not installed.
- The AI engine (llama.cpp) is downloaded from its official GitHub release, verified with the GitHub file digest (SHA-256) and runs only on 127.0.0.1. Models are downloaded from Hugging Face and each file is verified against the SHA-256 published by Hugging Face.
- Tauri capabilities follow least privilege; the CSP allows local resources only.

## Installation details

- **Windows:** a ready-made installer is published; see [Download and install](#download-and-install-windows).
  It installs for the current user only. If Microsoft Edge WebView2 is missing (it ships with Windows 11), the installer downloads it.
- **Linux and macOS:** no ready-made package has been published yet; build from source as described below.

On first launch pick a data folder (a USB stick or external disk works). The app creates `EG_AFET_Veri/` with `zim/`, `maps/`, `ai_models/`, `turkiye/`, `library_tr/`, `documents/`, `cache/` and `db/`. Then choose the **Basic** profile in the Package Manager.

## Development

Requirements: Node.js 20+, Rust (stable), platform dependencies ([Tauri prerequisites](https://tauri.app/start/prerequisites/)).

```bash
npm ci
npm run tauri dev        # run the app in development mode
npm run check            # svelte-check (TypeScript)
npm test                 # Vitest (i18n parity, theme contrast, geo/Morse, component tests)
cd src-tauri && cargo test --lib   # Rust tests (download resume, hashing, Turkish search…)
```

### Building for three platforms

```bash
# Windows (NSIS installer)
npm run tauri build

# Linux (AppImage + deb) — Ubuntu 22.04+
sudo apt install libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf
npm run tauri build

# macOS universal (Apple Silicon + Intel)
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run tauri build -- --target universal-apple-darwin
```

Artifacts land in `src-tauri/target/release/bundle/` (on macOS `target/universal-apple-darwin/release/bundle/`). Pushing a `v*` tag runs `.github/workflows/release.yml`, which builds all three platforms and creates a draft GitHub Release.

## Türkiye data preparation

The app downloads Türkiye data from its sources through the Package Manager. To carry prepared data to offline machines, build a single SQLite pack:

```bash
python scripts/build_turkiye_pack.py --out turkiye_pack.sqlite             # all 81 provinces (slow)
python scripts/build_turkiye_pack.py --only afad,faults                     # AFAD + faults only
python scripts/build_turkiye_pack.py --only health --provinces 06,34,35     # selected provinces
```

Load it in **Package Manager → Import data pack (SQLite)**. The script uses only the Python standard library.

## Data sources and known limitations

| Data | Source | Note |
|---|---|---|
| ZIM content | `opds.library.kiwix.org` (OPDS v2) | wikiHow is not in the Kiwix catalog, so it is not listed. |
| ZIM reader | `download.kiwix.org/release/kiwix-tools/` | GPL-3.0, therefore not bundled; downloaded on first use and MD5-verified. |
| Maps | Protomaps daily builds + `go-pmtiles extract` | Regions are extracted with HTTP Range requests. You can add your own mirror or local `.pmtiles` in Settings. |
| Assembly areas | AFAD/e-Devlet open data mirror (RKursatV) — 10 earthquake-zone provinces | The AFAD site blocks automated access; other provinces use OpenStreetMap `emergency=assembly_point`. CSV/GeoJSON import and manual entry are supported. |
| Health facilities | OpenStreetMap (Overpass) | A CSV importer exists for Ministry of Health lists. Duty pharmacies change daily and are not provided (a warning is shown). |
| Earthquakes | Kandilli, AFAD `apiv2`, EMSC FDSN, USGS GeoJSON | Cached with “updated at” time; falls back to other sources if one fails. |
| Active faults | GEM Global Active Faults (CC BY-SA 4.0) | The MTA Active Fault Map is not used because its redistribution licence is not open. |
| Turkish disaster library | Bundled guide + user imports + link downloads from allow-listed official domains | AFAD's publication page does not expose PDF links to automated access, so there is no bulk download. |
| Neighbourhood risk | Municipal open-data portals (CSV) | No national open dataset exists, so it works via import. |

Full licence list: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## License

MIT — see [LICENSE](LICENSE). EG AFET is an **EG ARGE MÜHENDİSLİK** product.

Contributors: Erdem GÜNEŞ, Geomatics Engineer (erdem.gunes@muhendis.me), Ersin GÜNEŞ, Computer Engineer (ersin.gunes@muhendis.me) — [muhendis.me](https://muhendis.me)
