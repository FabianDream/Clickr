# Clickr

A high-performance, ultra-lightweight native autoclicker for **Windows** (pure Win32 `user32` / `comctl32` / `gdi32`) and **macOS** (pure AppKit / CoreGraphics, Universal Apple Silicon + Intel) written in Rust with zero web wrappers or external GUI framework overhead.

## Performance
- **Tiny Native Binary:** Zero external crate dependencies on macOS (`Clickr.exe` ~335 KB on Windows; native Universal AppKit binary on macOS).
- **Minimal Memory Footprint:** ~1.8 MB RAM on Windows; pure native Cocoa/CoreGraphics views with no embedded runtime on macOS.
- **0% Idle CPU & 0% GPU:** Pure kernel-wait / Cocoa runloop when idle; <1% CPU when active.
- **High-Precision Timing:** Monotonic drift-compensated loop (`timeBeginPeriod(1)` + high-res waitable timer on Windows; sub-millisecond hybrid wait + `CGEvent` posting on macOS) for exact click rates up to 100 CPS with lag-spike protection and instant stop response.

## Features
- **Trigger Modes:**
  - **Toggle:** Press hotkey once to start, again to stop.
  - **Hold Hotkey:** Clicks only while the global hotkey is held down.
  - **Hold Mouse:** Clicks while holding your physical mouse button (ignores synthetic clicks emitted by Clickr).
- **Flexible Timing:** Set by **Click Rate** (CPS, CPM, CPH — max 100 CPS) or exact **Click Interval** (`hr`, `min`, `sec`, `ms`).
- **Mouse & Keyboard Support:**
  - **Mouse:** Left, Right, or Middle button (`Single`, `Double`, or `Hold`).
  - **Keyboard:** Any key (`Press` or `Hold`), with fail-safe release guards so inputs never get stuck.
- **Cursor Location:** Click at the **Current** cursor position or lock to **Specific (X, Y)** multi-monitor coordinates with an interactive screen picker.
- **Quality of Life:** Custom global hotkeys, unified dark UI theme, hover tooltips, automatic `.ini` persistence for settings and window position, and built-in GitHub auto-updater.

## macOS Installation & Permissions
1. Download `Clickr-macOS.dmg` (or `Clickr-macOS.zip`) from Releases and drag `Clickr.app` into `/Applications`.
2. Because the app is ad-hoc signed, if macOS says the app cannot be opened or is damaged, run once in Terminal:
   ```bash
   xattr -cr /Applications/Clickr.app
   ```
3. Grant **Accessibility** access so Clickr can listen for global hotkeys and simulate mouse/keyboard events:
   - **System Settings → Privacy & Security → Accessibility** → enable **Clickr**.

## Build & Run
Requires **Rust 1.70+**.

### Windows
```powershell
# Build optimized release binary (outputs to target\release\clickr.exe)
cargo build --release

# Run unit tests
cargo test
```

### macOS
```bash
# Run unit tests
cargo test

# Build optimized release binary & Clickr.app / .zip / .dmg
chmod +x scripts/bundle_macos.sh
./scripts/bundle_macos.sh          # host architecture
./scripts/bundle_macos.sh --universal  # Apple Silicon + Intel universal binary
```

## Project Structure
- [src/main.rs](src/main.rs) — Platform entry point, Win32 window & message loop.
- [src/ui.rs](src/ui.rs) — Shared dark theme palette/layout constants & Win32 GDI UI.
- [src/macos/](src/macos/) — Native AppKit UI, CoreGraphics drawing, Objective-C FFI & macOS event loop.
- [src/clicker.rs](src/clicker.rs) — `SendInput` (Windows) / `CGEvent` (macOS) simulation, drift-compensated timer, and worker thread.
- [src/hotkeys.rs](src/hotkeys.rs) — Global hotkeys & hooks (`RegisterHotKey`/`WH_*_LL` on Windows, `CGEventTap` on macOS).
- [src/keys.rs](src/keys.rs) — Canonical virtual key constants & macOS `CGKeyCode` translation.
- [src/settings.rs](src/settings.rs) — INI state and window position persistence.
- [src/updater.rs](src/updater.rs) — Native GitHub release checker & in-place updater (WinHTTP / `curl` + `ditto`).
- [build.rs](build.rs) & [scripts/bundle_macos.sh](scripts/bundle_macos.sh) — `.ico` / `.icns` icon generation and `.app`/`.dmg` packaging.

## License
[MIT License](LICENSE)
