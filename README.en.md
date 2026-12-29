<div align="center">

<img src="docs/gorseller/afis-en.png" alt="EG AFET – with you even when the internet and power are down" width="100%">

<br><br>

[Türkçe](README.md) · **English**

[![Latest release](https://img.shields.io/github/v/release/ErdemGns/EG-afet?label=release&color=E8901C)](https://github.com/ErdemGns/EG-afet/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-15233A)](LICENSE)
![Free](https://img.shields.io/badge/free-no%20account-2E9E5B)

[**Download**](#download) · [**What it does**](#features) · [**How to use**](#usage) · [**FAQ**](#faq) · [**Developers**](#developers)

</div>

## What is EG AFET?

In a major earthquake the **internet, phones and electricity** are often the first things to go, right when you need information most:
*Where is the assembly area? Which hospital is closest? How do I stop bleeding? How do I make water safe?*

**EG AFET downloads that knowledge to your computer beforehand.** When the connection drops, the maps, guide, library and tools keep working. The interface is available in Turkish and English, and the local data focuses on Türkiye.

> [!IMPORTANT]
> EG AFET does not replace official warning and rescue services. In an emergency, call **112** first.

<a id="download"></a>

## ⬇️ Download

<div align="center">

<a href="https://github.com/ErdemGns/EG-afet/releases/latest/download/EG-AFET-Windows-x64-Setup.exe"><img src="docs/gorseller/indir-windows.svg" alt="Download for Windows (.exe)" width="264"></a>
&nbsp;
<a href="https://github.com/ErdemGns/EG-afet/releases/latest/download/EG-AFET-macOS-Universal.dmg"><img src="docs/gorseller/indir-macos.svg" alt="Download for macOS (.dmg)" width="264"></a>
<br><br>
<a href="https://github.com/ErdemGns/EG-afet/releases/latest/download/EG-AFET-Linux-x64.AppImage"><img src="docs/gorseller/indir-linux.svg" alt="Download for Linux (.AppImage)" width="264"></a>
&nbsp;
<a href="https://github.com/ErdemGns/EG-afet/releases/latest/download/EG-AFET-Linux-x64.deb"><img src="docs/gorseller/indir-linux-deb.svg" alt="Download for Ubuntu / Debian (.deb)" width="264"></a>

Free · No account · [All releases](https://github.com/ErdemGns/EG-afet/releases)

</div>

### Installation

<details open>
<summary><b>🪟 Windows</b> (10 / 11, 64-bit)</summary>

1. Double-click **`EG-AFET-Windows-x64-Setup.exe`**.
2. If "Windows protected your PC" appears, choose **More info → Run anyway**.
3. Pick a language and finish the setup. No admin password is needed.
4. Open **EG AFET** from the Start menu.

</details>

<details>
<summary><b>🍎 macOS</b> (Apple Silicon and Intel)</summary>

1. Open **`EG-AFET-macOS-Universal.dmg`** and drag **EG AFET** to **Applications**.
2. Open the app. If macOS blocks it the first time, close the warning.
3. Go to **System Settings → Privacy & Security**, scroll down, choose **Open Anyway** and confirm. This is needed only once.

</details>

<details>
<summary><b>🐧 Linux</b> (64-bit, Ubuntu 22.04 or newer)</summary>

**Ubuntu / Debian (`.deb`)**, in the download folder:

```bash
sudo apt install ./EG-AFET-Linux-x64.deb
```

**Other distributions (`.AppImage`)**, no installation needed:

```bash
chmod +x EG-AFET-Linux-x64.AppImage
./EG-AFET-Linux-x64.AppImage
```

If the AppImage does not start, install your distribution's FUSE 2 package (Ubuntu 22.04: `libfuse2`, 24.04: `libfuse2t64`).

</details>

> [!NOTE]
> **Why the security warning?** The installers do not carry a paid developer certificate, so Windows and macOS warn about them.
> Download only from this page. SHA-256 values are on the [release page](https://github.com/ErdemGns/EG-afet/releases/latest).
>
> The Linux and macOS packages are new: they were checked to start on clean virtual machines, but have not been tested in depth in daily use yet. Please [report problems](https://github.com/ErdemGns/EG-afet/issues).

<a id="features"></a>

## ✨ What it does

<table>
<tr>
<td width="50%" valign="top">
<img src="docs/gorseller/harita.png" alt="Offline map screen">
<h3>🗺️ Offline map</h3>
Assembly areas, hospitals, pharmacies and fault lines on one map. Save your home to see the <b>distance and direction</b> to the nearest point.
</td>
<td width="50%" valign="top">
<img src="docs/gorseller/saglik.png" alt="Health facilities screen">
<h3>🏥 Places near you</h3>
Lists the closest hospitals, pharmacies, blood centres and assembly areas. Add missing assembly areas yourself.
</td>
</tr>
<tr>
<td valign="top">
<img src="docs/gorseller/rehber.png" alt="Survival guide screen">
<h3>📖 Survival guide</h3>
Earthquakes, first aid, water, fire, shelter, under rubble… ready right after installation, <b>nothing to download</b>.
</td>
<td valign="top">
<img src="docs/gorseller/araclar.png" alt="Emergency tools screen">
<h3>🎒 Emergency tools</h3>
Go-bag checklist, family plan, water and food calculator, SOS light, Morse translator, “I'm safe” message and more: <b>13 tools</b>.
</td>
</tr>
<tr>
<td valign="top">
<img src="docs/gorseller/depremler.png" alt="Earthquakes screen">
<h3>📈 Recent earthquakes</h3>
Kandilli, AFAD, EMSC and USGS data together. The last list stays visible offline.
</td>
<td valign="top">
<img src="docs/gorseller/paketler.png" alt="Package manager screen">
<h3>📦 Easy downloads</h3>
Pick a ready-made profile and the app does the rest. Interrupted downloads <b>resume where they stopped</b>.
</td>
</tr>
</table>

**Also included:**

- 📚 **Library:** download Wikipedia and similar sources to read offline; add your own PDFs and search inside them.
- 🤖 **AI assistant:** runs on your own computer. Once a model is downloaded it needs no internet, and it can cite the data you downloaded.
- 🔒 **Document vault:** keep encrypted copies of ID, deed and insurance documents.

<a id="usage"></a>

## 🚀 How to use

| | Step | What to do |
|:-:|---|---|
| **1** | **Pick a folder** | On first launch choose where data is stored. A USB stick or external disk works too. |
| **2** | **Download while online** | Choose the **Basic** profile in the **Package Manager** (about 5 GB for Türkiye), or just your province map and assembly areas. |
| **3** | **Save your home** | Mark home, work and school on the **Map**. Look up your official assembly area and add it. |
| **4** | **Get prepared** | Tick off the go-bag checklist and print your family plan in **Emergency Tools**. |

<a id="faq"></a>

## ❓ FAQ

<details>
<summary><b>Does it really work offline?</b></summary>

Yes. The guide and tools work right after installation; maps, library and AI work offline once downloaded. New downloads and refreshing the earthquake list need internet.

</details>

<details>
<summary><b>Is my data sent anywhere?</b></summary>

No. Your places, documents and chats stay on your computer and no usage data is collected.
While online, the app refreshes the earthquake list and small data packages on its own. You can turn this off in the data and storage section of **Settings**.

</details>

<details>
<summary><b>How much space does it need?</b></summary>

For Türkiye, roughly: **Basic 5 GB**, **Standard 35 GB**, **Full more than 300 GB**. You can also pick packages one by one.

</details>

<details>
<summary><b>How do I update?</b></summary>

Download and run the new installer from this page. Your data lives in a separate folder and is not deleted.

</details>

<details>
<summary><b>How current is the information?</b></summary>

As current as your last download.

**Assembly area records are incomplete.** The AFAD-sourced data dates from February 2023; it is concentrated in earthquake-zone provinces such as Hatay, Kahramanmaraş, Gaziantep and Şanlıurfa and has nothing for Adana. The rest comes from OpenStreetMap, which has few records and none at all for many provinces. Look up your own assembly area on the official e-Devlet service now and add it to the app by hand.

</details>

<a id="developers"></a>

## 🛠️ Developers and technical details

Tauri 2 (Rust) · Svelte 5 + TypeScript · MapLibre + PMTiles · SQLite FTS5 · llama.cpp — see [AGENTS.md](AGENTS.md), [architecture](docs/ARCHITECTURE.md), [changelog](CHANGELOG.md) (in Turkish)

<details>
<summary><b>Building from source</b></summary>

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

</details>

<details>
<summary><b>Security</b></summary>

- Internet access is limited to allow-listed domains; redirects are followed only over HTTPS and within the allow-list.
- Downloaded packages are verified with SHA-256 (or the MD5 published by the source); unverified files are not installed.
- The AI engine (llama.cpp) runs only on 127.0.0.1.
- The vault uses AES-256-GCM and Argon2id and locks after 15 minutes of inactivity.

</details>

<details>
<summary><b>Türkiye data preparation</b></summary>

The app downloads Türkiye data from its sources through the Package Manager. To carry prepared data to offline machines, build a single SQLite pack:

```bash
python scripts/build_turkiye_pack.py --out turkiye_pack.sqlite             # all 81 provinces (slow)
python scripts/build_turkiye_pack.py --only afad,faults                     # AFAD + faults only
python scripts/build_turkiye_pack.py --only health --provinces 06,34,35     # selected provinces
```

Load it in **Package Manager → Import data pack (SQLite)**. The script uses only the Python standard library.

</details>

<details>
<summary><b>Data sources and known limitations</b></summary>

| Data | Source | Note |
|---|---|---|
| ZIM content | `opds.library.kiwix.org` (OPDS v2) | wikiHow is not in the Kiwix catalog, so it is not listed. |
| ZIM reader | `download.kiwix.org/release/kiwix-tools/` | GPL-3.0, therefore not bundled; downloaded on first use and MD5-verified. |
| Maps | Protomaps daily builds + `go-pmtiles extract` | Regions are extracted with HTTP Range requests. You can add your own mirror or local `.pmtiles` in Settings. |
| Assembly areas | AFAD/e-Devlet open data mirror (RKursatV) — earthquake zone, partial coverage (none for Adana) | The AFAD site blocks automated access; other provinces use OpenStreetMap `emergency=assembly_point`. CSV/GeoJSON import and manual entry are supported. |
| Health facilities | OpenStreetMap (Overpass) | A CSV importer exists for Ministry of Health lists. Duty pharmacies change daily and are not provided (a warning is shown). |
| Earthquakes | Kandilli, AFAD `apiv2`, EMSC FDSN, USGS GeoJSON | Cached with “updated at” time; falls back to other sources if one fails. |
| Active faults | GEM Global Active Faults (CC BY-SA 4.0) | The MTA Active Fault Map is not used because its redistribution licence is not open. |
| Turkish disaster library | Bundled guide + user imports + link downloads from allow-listed official domains | AFAD's publication page does not expose PDF links to automated access, so there is no bulk download. |
| Neighbourhood risk | Municipal open-data portals (CSV) | No national open dataset exists, so it works via import. |

Full licence list: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

</details>

---

<div align="center">

<img src="public/logo.svg" alt="" width="72">

**EG AFET** is an **EG ARGE MÜHENDİSLİK** product · [MIT license](LICENSE) · [muhendis.me](https://muhendis.me)

Erdem GÜNEŞ, Geomatics Engineer (erdem.gunes@muhendis.me) · Ersin GÜNEŞ, Computer Engineer (ersin.gunes@muhendis.me)

</div>
