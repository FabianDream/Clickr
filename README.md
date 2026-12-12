# Clickr

A high-performance, ultra-lightweight native autoclicker for **Windows**, **macOS**, and **Linux** written in Rust with zero web wrappers or external GUI framework overhead:
- **Windows:** Pure Win32 (`user32` / `comctl32` / `gdi32`).
- **macOS:** Pure AppKit & CoreGraphics (Universal Apple Silicon + Intel).
- **Linux:** Pure X11 + XTest + XInput2 + Xft (X11 & XWayland).

## Performance
- **Tiny Native Binary:** Zero external crate dependencies on macOS & Linux (`Clickr.exe` ~440 KB on Windows; compact standalone native binaries on macOS & Linux).
- **Minimal Memory Footprint:** Minimal RAM usage with pure native rendering and zero embedded runtimes.
- **0% Idle CPU & 0% GPU:** Kernel-wait message loop (Windows), Cocoa runloop (macOS), and `poll()` X11 loop (Linux) when idle; <1% CPU during normal clicking.
- **High-Precision Timing:** Monotonic drift-compensated loop (`timeBeginPeriod(1)` + high-res waitable timer on Windows; sub-millisecond hybrid wait on macOS & Linux) for exact click rates up to 100 CPS with lag-spike protection and instant stop response.

## Features
- **Trigger Modes:**
  - **Toggle:** Press hotkey once to start, again to stop.
  - **Hold Hotkey:** Clicks only while the global hotkey is held down.
  - **Hold Mouse:** Clicks while holding your physical mouse button (ignores synthetic clicks emitted by Clickr via `LLMHF_INJECTED` on Windows, `CLICKR_EVENT_MAGIC` on macOS, and XTest device filtering via XInput2 on Linux).
- **Flexible Timing:** Set by **Click Rate** (CPS, CPM, CPH — max 100 CPS) or exact **Click Interval** (`hr`, `min`, `sec`, `ms`).
- **Mouse & Keyboard Support:**
  - **Mouse:** Left, Right, or Middle button (`Single`, `Double`, or `Hold`).
  - **Keyboard:** Any key (`Press` or `Hold`), with fail-safe release guards so inputs never get stuck.
- **Cursor Location:** Click at the **Current** cursor position or lock to **Specific (X, Y)** screen coordinates with an interactive screen picker (`Pick`).
- **Repeat Limit:** Run indefinitely (`0`) or stop automatically after `N` clicks/presses.
- **Quality of Life:** Custom global hotkeys, unified dark UI theme, hover tooltips, automatic `.ini` persistence for settings and window position, and built-in GitHub auto-updater (right-click the window on Linux, window system menu on Windows, or app menu bar on macOS to check manually).

## Installation & Platform Notes

### Windows
Download `Clickr.exe` from Releases and run it directly—no installation required. Settings are stored in `%APPDATA%\Clickr\settings.ini`.

### macOS
1. Download `Clickr.macos.dmg` (or `Clickr.macos.zip`) from Releases and drag `Clickr.app` into `/Applications`.
2. Because the app is ad-hoc signed, if macOS Gatekeeper blocks opening it, run once in Terminal:
   ```bash
   xattr -cr /Applications/Clickr.app
   ```
3. Grant **Accessibility** access so Clickr can listen for global hotkeys and simulate mouse/keyboard events:
   - **System Settings → Privacy & Security → Accessibility** → enable **Clickr**.
4. **If Accessibility keeps prompting after an update:** Ad-hoc signed builds change their code identity on every release, leaving a stale "enabled" toggle in System Settings. Click **Fix Permission** in Clickr's alert dialog (or quit Clickr and run `tccutil reset Accessibility com.fabiandream.clickr` in Terminal), then re-enable Clickr in System Settings.
5. Settings are stored in `~/Library/Application Support/Clickr/settings.ini`.

> **Maintainer note (preserving macOS permissions across updates):** To give releases a stable signing identity so macOS keeps Accessibility permissions across updates, create a self-signed code-signing certificate **once** on a Mac (**Keychain Access → Certificate Assistant → Create a Certificate**, Certificate Type: **Code Signing**), export it as a `.p12`, and add two repository secrets in GitHub:
> - `MACOS_CERT_P12` — base64-encoded `.p12` (`base64 -i cert.p12 | pbcopy`)
> - `MACOS_CERT_PASSWORD` — the `.p12` export password
>
> Keep using the same certificate for future releases (switching certificates invalidates existing permissions once).

### Linux (X11 / XWayland)
1. Download `Clickr.linux-x86_64` from Releases and make it executable:
   ```bash
   chmod +x Clickr.linux-x86_64
   ./Clickr.linux-x86_64
   ```
2. Requires an X11 or XWayland session (`$DISPLAY`) with standard X11 runtime libraries (`libx11`, `libxtst`, `libxi`, `libxft`, which are pre-installed on most desktop distros).
3. Settings are stored in `~/.config/Clickr/settings.ini` (or `$XDG_CONFIG_HOME/Clickr/settings.ini`).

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

### Linux
Install the X11 development headers first:
- **Ubuntu / Debian:** `sudo apt install libx11-dev libxtst-dev libxi-dev libxft-dev`
- **Fedora:** `sudo dnf install libX11-devel libXtst-devel libXi-devel libXft-devel`
- **Arch Linux:** `sudo pacman -S libx11 libxtst libxi libxft`

```bash
# Run unit tests
cargo test

# Build optimized release binary (outputs to target/release/clickr)
cargo build --release
```

## Project Structure
- [src/main.rs](src/main.rs) — Platform entry point and Win32 window/message loop.
- [src/ui.rs](src/ui.rs) — Shared dark palette/layout constants, tooltip copy & Win32 GDI UI.
- [src/macos/](src/macos/) — Native AppKit UI, CoreGraphics drawing, Objective-C FFI & macOS event loop.
- [src/linux/](src/linux/) — Native X11/Xft UI, XTest/XInput2 FFI & `poll()` event loop.
- [src/clicker.rs](src/clicker.rs) — Input simulation (`SendInput` / `CGEvent` / `XTest`), drift-compensated timer & worker thread.
- [src/hotkeys.rs](src/hotkeys.rs) — Global hotkeys & hooks (`RegisterHotKey`/`WH_*_LL`, `CGEventTap`, `XGrabKey`/`XInput2`).
- [src/keys.rs](src/keys.rs) — Canonical virtual key constants, macOS `CGKeyCode`, and X11 `KeySym` translation.
- [src/settings.rs](src/settings.rs) — INI state and window position persistence.
- [src/updater.rs](src/updater.rs) — Native GitHub release checker & in-place updater (WinHTTP / `curl` + `ditto`).
- [build.rs](build.rs) & [scripts/bundle_macos.sh](scripts/bundle_macos.sh) — `.ico` / `.icns` / ARGB icon generation and macOS `.app`/`.dmg` packaging.

## License
[MIT License](LICENSE)
