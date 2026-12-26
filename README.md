<div align="center">
  <img src="assets/icon.png" alt="ReelSet Logo" width="108" />
  <h1>ReelSet · 映集</h1>
  <p><strong>A local-first, non-destructive desktop media asset manager — native Rust UI, zero WebView.</strong></p>
  <p>
    <a href="README.md">English</a> | <a href="README.zh-CN.md">简体中文</a>
  </p>
  <p>
    <img src="https://img.shields.io/badge/license-MIT-orange" alt="License: MIT" />
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-blue" alt="Platform: Windows" />
    <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20NSH-coral" alt="Built with Rust + NSH" />
  </p>
</div>

## Features

ReelSet (映集) is a fast, native desktop asset manager for creatives who keep images, audio, video, fonts, and project files scattered across drives. It is built **entirely in Rust on top of NSH (Native Shell) 0.11** — on Windows it renders directly with **Win32 + Direct2D / DirectWrite**, with **no Electron, no WebView2, and no JavaScript runtime**.

**Core philosophy: index, never touch your originals.** ReelSet only scans folders you explicitly add. It never moves, renames, or deletes files on disk, never modifies embedded metadata, and never auto-extracts archives. Tags, ratings, color labels, and collections live in a local **SQLite (WAL + FTS5)** database.

![ReelSet Home Overview](assets/screenshots/overview.png)

### Highlights

- **9 built-in media categories**
  - **Enabled by default:** Images (JPG, PNG, WebP, SVG, GIF, RAW, …), Audio (MP3, FLAC, WAV, OGG, …), Video (MP4, MKV, MOV, WebM, …), and Fonts (TTF, OTF, WOFF2).
  - **Opt-in on demand:** Design source files (PSD, AI, Sketch, Fig, XCF), 3D models (GLB, glTF, FBX, OBJ, STL), Documents & e-books (PDF, EPUB, CBZ, TXT, Markdown, DOC, DOCX — with built-in text preview for TXT, Markdown and Word), Subtitles & lyrics (SRT, ASS, SSA, VTT, LRC), and Archives (ZIP, 7Z, RAR, TAR, GZ — indexed only, never auto-extracted). Each category has its own toggle and scanning status banner.
- **Real, resilient folder scanning**
  - Two-pass background scanning on worker threads: first counts matching files to report a real progress percentage, then writes to SQLite in transactions (batches of 300).
  - Pause, resume, and cancel from the Task Center.
  - **Real-time Windows file watching**: built-in `ReadDirectoryChangesW` background watchers monitor your source directories for additions, renames, modifications, and deletions — the index and UI update automatically within ~1 second without manual rescan. Deleted files are **removed from the index directly** (along with tag/collection links); they are never kept as stale "offline / source unknown" entries. If an entire source root becomes unreachable (e.g. an unplugged USB drive), existing entries are safely kept to protect your tags until the drive returns.
  - **Force full re-index on Rescan**: clicking *Rescan* (or *Rescan all directories*) reconciles with the real disk contents — upserting current files while preserving tags, ratings, favorites, and color labels, and purging index rows (plus orphaned tags) for files that no longer exist on disk.
  - Global and per-directory glob exclusion rules (e.g. `*.tmp`, `Exports`), plus custom file-extension-to-category mappings.
- **Three-pane desktop workspace**
  - Custom 44px title bar with system window dragging, double-click to maximize, custom window controls with Windows 11 Snap Layouts support, and live scan progress on the toolbar button.
  - Category & source-directory sidebar with live counters, offline indicators, and smart views (Favorites, Recent, Collections, Duplicates, Offline).
  - Multi-column virtualized grid (`list().columns(n)`) and list view with adjustable thumbnail size, sorting, and quick format chips.
- **Rich organization & search**
  - Detail inspector: 1–5 star ratings, favorites, tags, 5-color labels, file metadata, and instant updates on cards without full-grid redraws.
  - Multi-select batch bar (batch favorite, tag, add to collection), cross-directory **collections** (references only, no file copies).
  - `Ctrl+K` command palette with query syntax (`type:video`, `ext:raw`, `tag:...`, `fav:true`) plus an advanced filter drawer (format, rating, source, favorites, offline state).
- **Native media preview**
  - Fullscreen image viewer with smooth zoom transitions.
  - Embedded video playback via **Windows Media Foundation** (custom control overlay, play/pause, progress, mute toggle; `Space` to play/pause, `←` / `→` to switch items).
  - Audio audition (WAV / MP3) via **IMFSourceReader + XAudio2**, which handles both English and Chinese file paths reliably.
  - Font preview sheet and format-specific cards for non-previewable source files.
- **Exact duplicate detection**: groups files by size, then compares full contents using a streaming **SHA-256** implementation (pure Rust, zero extra crates). Reveals duplicates in File Explorer; **never auto-deletes anything**.
- **Desktop integration & themes**: native Windows folder picker (`IFileOpenDialog`), drag-and-drop folders or files straight into the window to import and scan, reveal in Explorer, open with default app, system tray icon & menu with optional close-to-tray, JSON metadata export, dark/light themes with smooth native transitions, and `Esc` to dismiss overlays.
- **Clean first-run experience**: the library starts completely empty — add only the folders you actually want managed. ReelSet never creates sample folders or adds test sources on your disk.

---

## Installation & Deployment

You can either download a prebuilt package from **GitHub Releases** or build it yourself from source.

### Option 1: Download from Releases (no toolchain required)

1. Go to the **[Releases](https://github.com/qyjhaizaishangke/ReelSet/releases)** page.
2. Download the latest Windows release asset for `x64`:
   - **`ReelSet-Setup-x.x.x-x64.exe`** — the **Inno Setup installer** (recommended). Installs per-user to `%LOCALAPPDATA%\Programs\ReelSet` **without administrator rights**, creates Start Menu shortcuts, supports optional desktop icons, in-place upgrades (automatically closing a running ReelSet during install), and clean uninstall from Windows *Settings → Apps*; or
   - a **portable archive** (`ReelSet-x.x.x-windows-x64.zip` — extract and run `ReelSet.exe` directly).
3. Launch **ReelSet**. No Python, Node.js, browser runtime, or Rust toolchain is required on your machine.
   - *Note:* if a release is distributed without a paid code-signing certificate, Windows SmartScreen may show a blue prompt on first run — click **More info → Run anyway** (or use the portable build).
4. Click **Add directory** (or drag a folder into the window) to start indexing your media.

> **System requirements:** Windows 10 (1809+) or Windows 11 (64-bit). Built-in video preview uses Windows Media Foundation codecs; for niche codecs such as ProRes or RMVB, you can open the file with an external player via *Open with default app*.

Your index database and settings are stored locally in `%APPDATA%\ReelSet\` (uninstalling or removing a source folder from ReelSet never deletes your original media files).

### Option 2: Build from source

#### Prerequisites (Windows)

1. **Rust (MSVC toolchain, stable)** via [rustup](https://rustup.rs/) — default host `x86_64-pc-windows-msvc`.
2. **Visual Studio Build Tools** (2022 or later) with the **Desktop development with C++** workload and a **Windows 10 / 11 SDK**.
   - The Windows SDK's `rc.exe` is used automatically by `build.rs` to embed the app icon (`assets/icon.ico`) and version information into the executable — zero extra crates required.
3. *(Optional)* **NSH CLI** (`v0.11.0`) for `nsh` workflows. Pure Cargo builds and runs the app directly without it.

#### Build steps

```powershell
# Clone the repository
git clone https://github.com/qyjhaizaishangke/ReelSet.git
cd ReelSet

# Build the optimized release executable (icon embedded)
cargo build --release

# Or run directly in development mode
cargo run
```

The compiled standalone executable is located at:

```text
target/release/nsh-app-reelset.exe
```

Because the binary is pure Rust native code with bundled SQLite and an embedded icon and tray icon, you can distribute `nsh-app-reelset.exe` on its own or package it into a `.zip` / installer and upload it to GitHub Releases.

#### Build a Windows `.exe` installer (not just a raw exe)

`cargo build --release` produces the standalone executable. To turn it into a real **setup wizard installer** with shortcuts and an uninstaller, this repo ships an **Inno Setup 6** script and build script:

1. Install **Inno Setup 6** (one-time setup):
   ```powershell
   winget install -e --id JRSoftware.InnoSetup
   ```
2. Run the build script (it compiles the release binary, stages `ReelSet.exe`, and invokes `ISCC.exe` on `installer/ReelSet.iss`):
   ```powershell
   # PowerShell (add -Offline to build with cached crates only)
   powershell -ExecutionPolicy Bypass -File scripts\build-installer.ps1

   # Or skip recompiling if target/release/nsh-app-reelset.exe is already fresh
   powershell -ExecutionPolicy Bypass -File scripts\build-installer.ps1 -SkipBuild
   ```

The resulting installer is written to **`dist/ReelSet-Setup-<version>-x64.exe`** (around **11 MB**). It includes:

- English and Simplified Chinese wizard pages (the Simplified Chinese language file is bundled in `installer/ChineseSimplified.isl`, so CI builds work too).
- Custom ReelSet icon on the setup wizard, installed app, Start Menu shortcut, optional desktop shortcut, and uninstaller entry.
- Per-user installation (`PrivilegesRequired=lowest`, no UAC prompt) with license page, post-install *Launch ReelSet* option, silent upgrade support (`CloseApplications=yes`), and automatic `unins000.exe` uninstaller.

> Alternative official NSH flow: `nsh package --target windows --offline` also supports pure Rust apps (`"root"` in `nsh.json`) and writes its own Inno Setup script and `-setup.exe` into `.nsh/out/` when Inno Setup 6 is installed.

#### Run tests

```powershell
# Unit + end-to-end integration tests (real disk scanning, SQLite persistence, SHA-256)
cargo test --offline --lib
```

#### Project layout

```text
build.rs              Embeds assets/icon.ico and VERSIONINFO into the Windows .exe via rc.exe
nsh.json              NSH project metadata & icon configuration
src/
  main.rs             Windows GUI-subsystem entry point
  lib.rs              Root App component, shortcuts, tray, drag-drop import, overlays
  model.rs            Media categories, scan rules, views, and query parser
  db.rs               SQLite persistence (sources, items, tags, collections, settings)
  scanner.rs          Two-pass directory walker, exclusions, SHA-256, sample generator
  ui_state.rs         Signal-based state container and application actions
  theme.rs            Dark / light color tokens matching design/css/styles.css
  widgets.rs          Rounded buttons, chips, toggle switches, inputs, modal/drawer frames
  shell.rs            Custom title bar content and left navigation sidebar
  views_browse.rs     Overview, browsing, virtual grid/list, collections, duplicates
  views_settings.rs   Five settings tabs (sources, rules, appearance, cache, privacy)
  panels.rs           Inspector, fullscreen preview, command palette, drawers, modals, toasts
assets/               App icons (.svg / .ico / .png) and README screenshots
tests/fixtures/       Small video fixture used only by `cargo test` (excluded from release builds)
installer/            Inno Setup 6 script (ReelSet.iss) + bundled Simplified Chinese language file
scripts/              build-installer.ps1 one-click release + installer build script
design/               High-fidelity interactive HTML prototype & design system reference
feature/              Product requirements (PRD), media type matrix, and data architecture docs
```

---

## License

ReelSet is open-sourced under the **[MIT License](LICENSE)**.

You are free to use, copy, modify, merge, publish, and distribute it, including in commercial projects, as long as the original copyright notice and license text are retained.

---

Built with **[NSH (Native Shell)](https://github.com/longbridge/nsh)** — Longbridge's Rust-native UI framework.
