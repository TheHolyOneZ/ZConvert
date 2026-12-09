<img src="src/assets/logo.png" width="64" alt="ZConvert" />

# ZConvert

**A batch file converter that runs on your own computer.** No uploads, no accounts, no telemetry.

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Version](https://img.shields.io/badge/version-0.1.1-informational)]()
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)]()

---

![ZConvert screenshot](image.png)

---

## What it does

Drop files in, pick one or more new formats for each file, and convert. Photos, camera RAW files, documents, spreadsheets and data files are all handled in one list. The new files are saved next to the originals, or in a folder you choose.

---

## Features

- **Batch conversion**: drop many files at once and give each its own formats. One file can become several new files in one go.
- **Output folder per file**: save next to the original, pick a folder for one file, or set a default folder in Settings.
- **Existing files are safe by default**: when a file with the same name exists, ZConvert adds a number (`report_1.pdf`). You can switch this to replace or skip in Settings.
- **Metadata removal** (on by default, see [Metadata](#metadata) for exactly what is removed).
- **Photos stay upright**: the camera's rotation flag is applied to the pixels, so portrait photos come out the right way round.
- **Camera RAW development**: RAW files are demosaiced, white balanced and colour corrected with rawler. If that fails for a camera, the full-size preview inside the RAW file is used.
- **Format detection by content**: files are recognised by their first bytes, not only by the extension. Camera RAW files are recognised by their extension, since most of them look like TIFF inside.
- **History**: the last 500 conversions are kept on this computer between sessions. You can filter them by name, format or failures and open the folder of any result.
- **Files at the same time**: choose how many files convert in parallel (1 to 8) in Settings.
- **Offline**: no network calls, see [Privacy](#privacy).
- **Light and dark themes**, following your system by default.

---

## Supported formats

Formats marked * need LibreOffice installed (see [Requirements](#requirements)). Everything else works out of the box. Formats marked † use the Pandoc copy that ships with ZConvert.

### Images

| From | To |
|------|----|
| JPEG | PNG, WebP, AVIF, TIFF, BMP |
| PNG | JPEG, WebP, AVIF, TIFF, BMP |
| WebP | JPEG, PNG, AVIF, TIFF, BMP |
| TIFF | JPEG, PNG, WebP, AVIF, BMP |
| BMP | JPEG, PNG, WebP, AVIF, TIFF |
| AVIF | JPEG, PNG, WebP, TIFF, BMP |
| HEIC / HEIF | JPEG, PNG, WebP, AVIF, TIFF, BMP |
| SVG | PNG, JPEG, WebP |
| Camera RAW (NEF, CR2, CR3, DNG, ARW, ORF, RW2, RAF, PEF and more) | JPEG, PNG, TIFF |

Transparent images converted to JPEG or BMP get a white background. WebP is always saved without loss, so the quality setting applies to JPEG and AVIF.

### Documents

| From | To |
|------|----|
| Markdown | HTML, PDF*, DOCX†, ODT†, TXT |
| HTML | PDF*, Markdown†, DOCX†, ODT†, TXT† |
| TXT | PDF*, HTML, DOCX*, ODT* |
| DOCX | PDF*, ODT†, HTML†, Markdown†, TXT† |
| DOC | PDF*, DOCX*, ODT* |
| ODT | PDF*, DOCX†, HTML†, Markdown†, TXT† |
| EPUB | HTML†, DOCX†, Markdown†, TXT† |
| PDF | TXT |
| PPTX | PDF* |
| PPT | PDF*, PPTX* |

PDF to TXT reads the text layer of the PDF. Scanned pages that contain only images have no text to read.

### Spreadsheets and data

| From | To |
|------|----|
| XLSX | CSV, JSON, PDF* |
| XLS | CSV, JSON, XLSX*, PDF* |
| CSV | JSON |
| JSON | CSV |

Spreadsheet to CSV or JSON converts the first sheet. JSON to CSV takes a list of objects and uses every key it finds as a column.

---

## Metadata

**Remove metadata** is on by default. With it on:

- New image files contain no EXIF data: no camera model, GPS position, dates or author.
- PDF files lose their document information (author, title, producer, dates) and their XMP metadata.
- DOCX, ODT, XLSX and PPTX files lose their document properties: author, last editor, company, dates and custom properties.
- Documents converted with Pandoc drop the title, author and date the source file carried.

With it off, EXIF data from JPEG, PNG, WebP, HEIC and AVIF photos is copied into new JPEG, PNG and WebP files, with the rotation flag reset because the pixels are already rotated. TIFF, BMP and AVIF output never carries EXIF data. Documents keep the properties Pandoc or LibreOffice write.

---

## Requirements

- **LibreOffice** for every conversion to PDF and for opening DOC, PPT and PPTX files. It is not bundled, because it is several hundred megabytes. ZConvert finds an installed copy on its own: on the `PATH`, in `Program Files` on Windows, in `/Applications` on macOS, and in `/usr/lib`, `/opt`, Snap or Flatpak on Linux. Settings shows whether it was found. Formats that need it are marked in the list until it is installed.
- **HEIC and AVIF** are decoded with libheif. The installers from the releases page have libheif and both decoders built in, so there is nothing to install. If you build ZConvert yourself against your system's libheif, the decoders are often separate packages on Linux, for example `libheif-plugin-libde265` and `libheif-plugin-dav1d` on Debian and Ubuntu. ZConvert checks for the HEVC and AV1 decoders when it starts, shows the result in Settings, and says what to install when one is missing.

---

## Tech stack

| Layer | Technology |
|-------|-----------|
| UI | React 19, TypeScript, Tailwind CSS v4, GSAP |
| State | Zustand |
| Shell | Tauri v2 (Rust core) |
| Images | `image`, `ravif`, `libheif-rs`, `rawler`, `resvg` |
| Documents | Pandoc (bundled), LibreOffice (installed separately), `pulldown-cmark`, `lopdf` |
| Data | `calamine`, `csv`, `serde_json` |
| Fonts | Libre Franklin and Red Hat Mono, bundled through Fontsource |

---

## Building from source

### Prerequisites

- [Node.js](https://nodejs.org/) 20+ and [pnpm](https://pnpm.io/)
- [Rust](https://www.rust-lang.org/tools/install) (stable)
- The [Tauri prerequisites](https://tauri.app/start/prerequisites/) for your OS
- libheif 1.18 or newer with its development files:
  - Arch: `sudo pacman -S libheif`
  - Fedora: `sudo dnf install libheif-devel`
  - Debian 13 and Ubuntu 25.04 or newer: `sudo apt install libheif-dev`. Older Ubuntu releases ship a libheif that is too old, use vcpkg there.
  - macOS: `brew install libheif`
  - Windows: `vcpkg install "libheif[core,libde265,dav1d]:x64-windows-static-md"` with [vcpkg](https://vcpkg.io), then set `VCPKG_ROOT` to the vcpkg folder

  With vcpkg on Linux or macOS, install `libheif[core,libde265,dav1d]`, then set `PKG_CONFIG_PATH` to `<vcpkg>/installed/<triplet>/lib/pkgconfig` and `LIBHEIF_STATIC=1`. That links libheif into the app, which is how the release builds are made.

### Install dependencies

```bash
pnpm install
```

### Fetch Pandoc

```bash
pnpm fetch-sidecars
```

This downloads Pandoc 3.6.4 for the machine you are building on into `src-tauri/binaries/` as `zconvert-pandoc-<target>`, and checks its SHA-256 checksum against the value pinned in `scripts/fetch-sidecars.ts`. Add `--all` to fetch it for every supported target (Windows x64, Linux x64 and arm64, macOS x64 and arm64), or `--target <triple>` for one other target. The build needs this file, so run it once before the first `pnpm tauri dev`.

### Run and test

```bash
pnpm tauri dev
pnpm test
cd src-tauri && cargo test
```

`cargo test` runs the converter tests. The Pandoc tests run when the fetched Pandoc is present, and the LibreOffice tests run when LibreOffice is installed. Point `ZCONVERT_SAMPLES` at a folder of HEIC, AVIF and RAW files to convert real photos as part of the run.

### Build installers

```bash
pnpm tauri build
```

Installers end up in `src-tauri/target/release/bundle/`: NSIS `.exe` and `.msi` on Windows, `.dmg` on macOS, `.AppImage`, `.deb` and `.rpm` on Linux.

The installers on the releases page are built by `.github/workflows/release.yml` when a `v*` tag is pushed, and leave a draft release with a `SHA256SUMS.txt`. `.github/workflows/ci.yml` checks types, formatting, lints and tests, and builds on all three systems for every push to `main`.

---

## Project structure

```
ZConvert/
├── src/                        React UI
│   ├── components/             Views: file list, drop zone, settings, history, about
│   ├── ui/                     Buttons, dialog, toasts, segmented control, switch, slider
│   ├── store/jobStore.ts       Zustand state
│   ├── lib/formats.ts          Format list and which conversions are offered
│   ├── lib/runner.ts           Starting, stopping and tracking conversions
│   └── styles/globals.css      Design tokens and themes
├── src-tauri/
│   ├── binaries/               Pandoc, fetched by pnpm fetch-sidecars
│   └── src/
│       ├── commands.rs         Commands the UI calls
│       ├── detect.rs           Format detection
│       ├── sidecar.rs          Finding and running Pandoc and LibreOffice
│       ├── converters/         Image, RAW, SVG, document and data conversion, metadata removal
│       └── job/queue.rs        Running jobs, parallel limit, file name conflicts
├── scripts/
│   └── fetch-sidecars.ts       Pandoc download and checksum check
└── .github/
    ├── actions/libheif/        Static libheif build with vcpkg, shared by the workflows
    └── workflows/              CI and release builds
```

---

## Privacy

ZConvert makes no network requests. There is no telemetry, no update check and no analytics, and the Rust code has no HTTP client. Fonts are bundled, nothing is loaded from a CDN, and a strict content security policy is set. Pandoc runs in its sandbox mode, so it cannot fetch images a document links to. The links on the About page open your browser only when you click them.

One exception to know about: converting an HTML file to PDF opens it in LibreOffice, which loads images the page links to on the web. Images that a Markdown file links to on the web are left out before it reaches LibreOffice.

You can check all of this with a firewall or network monitor while converting.

---

## License

[GNU General Public License v3.0](https://www.gnu.org/licenses/gpl-3.0), see [LICENSE](LICENSE) for details.

The bundled Pandoc is unmodified and licensed under the GNU GPL v2 or later. Its source code is at [github.com/jgm/pandoc](https://github.com/jgm/pandoc).

---

## Author

**TheHolyOneZ**

- GitHub: [github.com/TheHolyOneZ](https://github.com/TheHolyOneZ)
- Projects: [zsync.eu](https://zsync.eu)

## Links

- Repository: [github.com/TheHolyOneZ/ZConvert](https://github.com/TheHolyOneZ/ZConvert)
- Website and downloads: [zsync.eu/zconvert](https://zsync.eu/zconvert/)
