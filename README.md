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

**Core philosophy: index, never touch your originals.** ReelSet only scans folders you explicitly add. It never moves, renames, or deletes files on disk, never modifies embedded metadata, and never auto-extracts archives. Tags, ratings, color labels, and collections live in a local **SQLite (WAL mode)** database.

![ReelSet Home Overview](assets/screenshots/overview.png)

### Highlights

- **9 independent media & file categories**
  - **Enabled by default:** Images (JPG, PNG, WebP, SVG, GIF, RAW, …), Audio (MP3, FLAC, WAV, OGG, …), Video (MP4, MKV, MOV, WebM, …), and Fonts (TTF, OTF, WOFF2).
  - **Opt-in on demand:** Design source files (PSD, AI, Sketch, Fig, XCF), 3D models (GLB, glTF, FBX, OBJ, STL), Documents & e-books (PDF, EPUB, TXT, Markdown, DOC, DOCX, CBZ, …), Subtitles (SRT, ASS, SSA, VTT, LRC), and Archives (ZIP, 7Z, RAR, TAR, GZ — only the archive file's own metadata is indexed, never auto-extracted). Subtitles and Archives each have their own toggle, settings card, and sidebar entry. Disabling a category's rule shows a banner on its page with a one-click button to re-enable scanning.
  - Map extra file extensions to any built-in category in Settings (*custom extension mapping*).
- **Resilient folder scanning & live file watching**
  - Two-pass background scanning on worker threads: first counts matching files to report a real progress percentage, then writes to SQLite in transactions (batches of 300). Supports global and per-source glob exclusions (hidden dot-files, lock files, and symlinked directories are skipped).
  - Pause, resume, and cancel tasks from the Task Center, with session task history.
  - **Real-time Windows file watching**: `ReadDirectoryChangesW` watchers monitor enabled source folders for additions, renames, modifications, and deletions. Deleted files are **removed directly from the index** (along with tag/collection links) and lists and counters refresh automatically. If an entire source root becomes unreachable (e.g. an unplugged USB drive), existing entries are kept to protect your tags, the source is marked offline, and syncing resumes once the drive returns.
  - **Force full re-index on Rescan**: *Rescan* reconciles with real disk contents — upserting current files while preserving tags, ratings, favorites, and color labels, and purging index rows (plus orphaned tags) for files that no longer exist on disk.
- **Three-pane desktop workspace & infinite scroll**
  - Custom 44px title bar with system window dragging, double-click to maximize, custom window controls with Windows 11 Snap Layouts support, and live scan progress on the toolbar button.
  - Sidebar with Overview, All Media, the 9 category entries, smart views (Recent, Favorites, Collections, Duplicates), and source folders (showing an offline badge when a source root is unreachable), each with live counters.
  - Multi-column virtualized grid (`list().columns(n)`) and list view with adjustable thumbnail size and quick format chips. Pages load 1000 items at a time and **prefetch the next page automatically** before you reach the bottom for seamless continuous scrolling.
- **Sort dropdown with per-category memory**
  - Custom styled sort dropdown with 5 fields (Date added, **File modified time**, File name, File size, Rating) and direction toggle (**Ascending / Descending**); the toolbar button shows the current field and direction arrow.
  - Each category and view remembers its own sort field and direction across app restarts, independently of other categories.
- **Rich organization & search**
  - Detail inspector: Preview/Play, Favorite, **Reveal in Explorer**, and **Open with default app** buttons all visible on the first screen, plus 1–5 star ratings, tags, 5-color labels, and file metadata.
  - Multi-select batch bar (favorite selected, batch tag, add to collection, clear selection), cross-directory manual **collections** (references only, no file copies).
  - `Ctrl+K` command palette and in-area search box supporting `type:video`, `ext:raw`, `tag:...`, `fav:true`, and `rating:4`, plus an advanced filter drawer (format, minimum rating, source folder, favorites-only toggle).
- **Native media & text preview**
  - **Double-click any media card to open preview**, and **click the empty backdrop around the preview to close it** (clicking inside a preview card never closes it). `Esc` closes and `←` / `→` steps through items.
  - Fullscreen image viewer with smooth zoom transitions.
  - Embedded video playback via **Windows Media Foundation** (custom controls: play/pause, progress bar, mute toggle; `Space` to play/pause).
  - Audio audition via **SourceReader + XAudio2**, handling both English and Chinese file paths reliably.
  - **Built-in text reader (TXT / MD / DOCX / DOC)**: auto-detects UTF-8 (with BOM), UTF-16, and GBK encodings and shows the encoding label; renders Markdown (headings, bold/italic, inline code, lists/tasks, quotes, code blocks) with a rendered/raw toggle; extracts headings and paragraphs from `.docx` (XML entities decoded) and rough readable text from legacy `.doc` (clearly labeled as rough extraction). Supports `A-`/`A+` font scaling, mouse text selection & copy, and caps reading/rendering (8 MB / 1200 blocks) to stay fast.
  - Other formats (RAW, PDF, design sources, etc.) show a format info card with one-click *Open with default app*.
- **Exact duplicate detection**: groups files by size, then compares full contents using a streaming **SHA-256** implementation (pure Rust, zero extra crates). Shows hash prefixes and file paths with *Reveal in Explorer* and *Ignore this group for this session* — **never auto-deletes anything**.
- **Desktop integration & themes**: native Windows folder picker (`IFileOpenDialog`), drag-and-drop folders straight into the window to import and scan, system tray icon & menu with optional close-to-tray, JSON metadata export (saved to the data directory), dark/light themes with smooth native transitions, and layered `Esc` dismissal for overlays.
- **Clean first-run experience**: the library starts completely empty — add only the folders you actually want managed. ReelSet never creates sample folders or adds test sources on your disk.

---

## Installation & Deployment

You can either download a prebuilt package from **GitHub Releases** or build it yourself from source.

### Option 1: Download from Releases (no toolchain required)

1. Go to the **[Releases](https://github.com/qyjhaizaishangke/ReelSet/releases)** page.
2. Download the latest Windows release asset for `x64`:
   - **`ReelSet-Setup-x.x.x-x64.exe`** — the **Inno Setup installer** (recommended). Installs per-user to `%LOCALAPPDATA%\Programs\ReelSet` **without administrator rights**, creates Start Menu shortcuts, supports optional desktop icons, in-place upgrades (automatically closing a running ReelSet during install), and clean uninstall from Windows *Settings → Apps*; or
   - **`ReelSet-Portable-x.x.x-x64.zip`** — a **portable archive**: extract it, open the `ReelSet` folder, and double-click `ReelSet.exe` (a short usage note is included). The index database is still stored in `%APPDATA%\ReelSet\`; delete the extracted folder to uninstall.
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

The resulting installer is written to **`dist/ReelSet-Setup-<version>-x64.exe`** (around **9.7 MB**). It includes:

- English and Simplified Chinese wizard pages (the Simplified Chinese language file is bundled in `installer/ChineseSimplified.isl`, so CI builds work too).
- Custom ReelSet icon on the setup wizard, installed app, Start Menu shortcut, optional desktop shortcut, and uninstaller entry.
- Per-user installation (`PrivilegesRequired=lowest`, no UAC prompt) with license page, post-install *Launch ReelSet* option, silent upgrade support (`CloseApplications=yes`), and automatic `unins000.exe` uninstaller.

To also create a **portable zip** for Releases, place the release executable inside a top-level `ReelSet/` folder in a `.zip` archive and name it `ReelSet.exe` (archive named `dist/ReelSet-Portable-<version>-x64.zip`) — no extra DLLs or runtimes are needed.

> Alternative official NSH flow: `nsh package --target windows --offline` also supports pure Rust apps (`"root"` in `nsh.json`) and writes its own Inno Setup script and `-setup.exe` into `.nsh/out/` when Inno Setup 6 is installed.

#### Run tests

```powershell
# Unit + integration tests (real disk scanning, SQLite persistence, SHA-256, sort persistence, text previews)
cargo test --offline --lib
```

#### Project layout

```text
build.rs              Embeds assets/icon.ico and VERSIONINFO into the Windows .exe via rc.exe
nsh.json              NSH project metadata & icon configuration
src/
  main.rs             Windows GUI-subsystem entry point
  lib.rs              Root App component, shortcuts, tray, folder drag-drop import, overlays, tests
  model.rs            9 category seeds, SortSpec sort encoding, FilterState, and query syntax parser
  db.rs               SQLite WAL persistence, parameterized filters, page/cursor queries, tags & settings
  scanner.rs          Two-pass scanner, glob exclusions, streaming SHA-256, reconcile & fast index removal
  watcher.rs          Windows ReadDirectoryChangesW live watchers with dual-channel debounced sync
  text_preview.rs     Text preview engine: encoding decode, Markdown parser, DOCX XML extract, DOC fallback
  ui_state.rs         Signal-based state container, infinite-scroll paging, per-category sort memory
  theme.rs            Dark / light color tokens matching design/css/styles.css
  widgets.rs          Rounded buttons, chips, toggle switches, inputs, modal/drawer frames
  shell.rs            Custom title bar content and left navigation sidebar
  views_browse.rs     Overview, browsing, sort dropdown panel, virtual grid/list, collections, duplicates
  views_settings.rs   Five settings tabs (sources, rules, appearance, performance stats, privacy/export)
  panels.rs           Inspector, media & text preview stages, command palette, drawers, modals, toasts
assets/               App icons (.svg / .ico / .png) and README screenshots
tests/fixtures/       Small video fixture used only by `cargo test` (excluded from release builds)
installer/            Inno Setup 6 script (ReelSet.iss) + bundled Simplified Chinese language file
scripts/              build-installer.ps1 one-click release + installer build script
design/               HTML interactive prototype & visual design system reference
feature/              Current feature docs (PRD, HTML feature guide, type rules, data & architecture)
```

---

## License

ReelSet is open-sourced under the **[MIT License](LICENSE)**.

You are free to use, copy, modify, merge, publish, and distribute it, including in commercial projects, as long as the original copyright notice and license text are retained.

---

Built with **[NSH (Native Shell)](https://github.com/longbridge/nsh)** — Longbridge's Rust-native UI framework.
