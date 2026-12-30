# Dymo LabelWriter App (Rust)

A compact, portable Windows app written in Rust for printing labels on a **DYMO LabelWriter 400 Turbo**. It uses the installed DYMO printer driver and the Windows print queue directly — no installer, no external runtime, and no telemetry.

![Dymo Label main window](screenshots/main-window.png)

## Screenshots

### Three-section template with QR code, borders, and per-section fonts

![Main window with three sections and QR code](screenshots/main-window.png)

### Single-body template with date position

![Single body template with date](screenshots/single-body.png)

Screenshots use demo text (`ACME SUPPLY CO.`, `123 Main Street`, `Springfield, IL 62704`).

## Features

- **Portable Windows app** — single executable, no installer, no runtime dependency.
- **Template thumbnails** — choose a three-section split, a full-label body, or a top/footer split. The section fields shown below the templates match the number of sections in the selected template.
- **Per-section text and fonts** — each section has its own font family, size, weight, italic style, and script. Font settings are retained between launches.
- **Auto-fit text** — if the selected font size is too large for a section, the text is rendered at the largest size (down to 6 pt) that fits all of the section's wrapped text.
- **Live preview** — approximate label rendering on the right side updates as settings and text change.
- **QR codes** — tick **QR code** beside a section to print that section's text as a QR code instead of text. QR codes scale to the section and follow alignment. QR text is limited to 213 bytes.
- **Borders and padding** — optional border around each non-empty section, with padding in inches and border thickness in points.
- **Page margins and date** — margins in inches inside the printer's minimum inset; optional local date in a selectable position.
- **Label sizes from the DYMO driver** — sizes come from the installed DYMO driver. The queue and default dimensions must match the loaded label roll.
- **Frequent label sizes at the top** — after a label size has been printed 5 or more times, it is shown at the top of the **Label size** list, marked with `★`, ordered by frequency, followed by the remaining sizes.
- **Direct printing** — **Print label** submits one label to the Windows print queue. **Printer properties...** opens the Windows driver properties for the DYMO printer.
- **Remembers settings** — label size, orientation, alignment, per-section fonts, template, borders/padding, margins, date position, QR options, and print-count history are stored in `%LOCALAPPDATA%\DymoLabel`. Label text and QR content are not saved.
- **Local only** — no network access, telemetry, or background services.

## Compatibility

- **OS:** 64-bit Windows (developed and tested on Windows 11 Home x64).
- **Printer:** DYMO LabelWriter 400 Turbo with the official DYMO printer driver installed.
- **Queue name:** The app currently targets a Windows print queue named exactly `DYMO LabelWriter 400 Turbo`.
- **DYMO software:** The DYMO desktop label app and SDK are **not required at runtime**. The app only needs the installed DYMO printer driver and Windows print queue. On the test setup, DYMO Label Software for Desktop Windows v8.7.4 (installer `DLS8Setup8.7.4.exe`) was used to install the DYMO LabelWriter 400 Turbo driver and queue; the DYMO Label app does not need to be open or used by this app.
- **Driver interface:** Reads label sizes using the Windows printer driver (`DeviceCapabilities`) and prints through the Windows print spooler / GDI.
- **Rust:** Requires a 64-bit Rust toolchain with the MSVC target to rebuild (tested with `rustc 1.101.0`).

Other DYMO models/queue names are not tested; the queue name is currently fixed in the source.

## Size and Memory

- **Executable size:** 427.5 KB (`437,760` bytes) — statically linked with the C runtime, no separate runtime redistributable needed.
- **Runtime memory:** approximately **15 MB working set** and **2.7 MB private memory** while running with the live preview enabled (measured on Windows 11 Home x64; peak working set ~15.2 MB).
- The process holds about 4 threads and 163 handles at idle with the preview active. Actual figures vary with Windows version, loaded fonts, label complexity, and system-managed shared libraries.

## How to Run

1. Download or clone this repository.
2. Install the official DYMO printer driver and make sure the Windows printer queue is named `DYMO LabelWriter 400 Turbo` (DYMO Label Software for Desktop Windows v8.7.4, `DLS8Setup8.7.4.exe`, provides this driver/queue; the DYMO label/software app is not needed at runtime).
3. Load the label roll and switch the printer on.
4. Run:

   ```text
   dist\DymoLabel-v2.exe
   ```

No installer is required.

## How to Install

The app is portable:

1. Copy `dist\DymoLabel-v2.exe` to any folder you like (for example, `C:\Tools\DymoLabel\`).
2. Optionally create a desktop shortcut:
   - Right-click `DymoLabel-v2.exe` → **Show more options** → **Send to** → **Desktop (create shortcut)**.
   - Or create a shortcut with **Target:** `...\DymoLabel-v2.exe` and **Start in:** the containing folder.
3. Run it from the shortcut. Settings are saved under `%LOCALAPPDATA%\DymoLabel` and reused on the next launch.

If Windows shows an unknown-publisher warning for a downloaded copy, use **More info** → **Run anyway** (the executable is built locally from the source in `src/`).

## Build from Source

Requirements:

- 64-bit Rust (`rustc`) with the MSVC linker/toolchain.
- Windows PowerShell to run the helper script (or invoke `rustc` directly).

From the repository root:

```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

This builds:

```text
dist\DymoLabel-v2.exe
```

Or run `rustc` directly:

```powershell
rustc --edition 2021 -C opt-level=z -C panic=abort -C target-feature=+crt-static -C strip=symbols src/main.rs -o dist/DymoLabel-v2.exe
```

The app uses `include!` to assemble the Rust source modules into one crate; no Cargo project or external crates are required.

## Project Structure

```text
.
├─ src/                     Rust source files
│  ├─ main.rs               Win32 window, message loop, startup
│  ├─ direct.rs             Print submission and settings persistence
│  ├─ extras.rs             Label sizes, fonts, alignment, frequent sizes
│  ├─ render.rs             Printing/preview layout and text auto-fit
│  ├─ sections.rs           Section controls and template definitions
│  ├─ gallery.rs            Template thumbnail drawing and commands
│  ├─ ui.rs                 UI layout and section-row visibility
│  ├─ live.rs               Live preview generation and refresh timer
│  ├─ preview.rs            Enhanced-metafile preview window
│  ├─ qr.rs                 QR code encoder
│  ├─ qr_controls.rs        QR checkbox state
│  ├─ margins.rs            Page margin controls
│  ├─ date.rs               Local date text and position
│  ├─ section_fonts.rs      Per-section font persistence
│  └─ ...
├─ dist/
│  └─ DymoLabel-v2.exe      Prebuilt portable executable
├─ screenshots/             README screenshots
├─ build.ps1                Build script
├─ README.md
└─ .gitignore
```

## Data and Settings

Settings are stored per Windows user in:

```text
%LOCALAPPDATA%\DymoLabel
```

| File | Contents |
|---|---|
| `settings.bin` | Saved Windows printer DEVMODE (orientation/label size) |
| `layout.txt` | Template selection, border, padding, border width |
| `appearance.txt` | Default font appearance and alignment |
| `section_fonts.txt` | Per-section font family, size, weight, italic, script |
| `margins.txt` | Page margins |
| `date.txt` | Date position |
| `qr-modes.txt` | QR enabled state for each section |
| `label_counts.txt` | Print count per label size (drives frequent sizes) |

Label text and QR content are intentionally not saved.

## Troubleshooting

- **Preview unavailable / DYMO printer not found:** Confirm the driver is installed and the Windows queue is named exactly `DYMO LabelWriter 400 Turbo`.
- **Print job stays in the Windows queue:** Check that the LabelWriter is powered on, connected via USB, and loaded with labels. Clear stuck jobs from the Windows print queue and try again. The app submits a normal Windows print job; the printer/driver must accept it.
- **Text is too small or wraps:** Reduce the amount of text, reduce padding, change the template, or choose a larger section.
- **Label dimensions look wrong:** Dimensions come from the DYMO driver. Compare the selected size against the loaded roll.
- **QR code will not fit:** Use a larger section, reduce padding, or shorten the QR text (maximum 213 bytes).
- **Shortcut opens the wrong copy:** Point the shortcut at `dist\DymoLabel-v2.exe` and set **Start in** to the folder containing it.
