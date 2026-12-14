# File Explorer (Windows)

A fast, lightweight, privacy-first Windows file explorer built in Rust with GPU-accelerated rendering.

## Features
- **Instant Performance:** Non-blocking background I/O so large folders (100,000+ files) never freeze the UI.
- **Modern Interface:** Tabs, dual-pane view, command palette, bulk rename, and instant search.
- **Built-in Archive Support:** Browse ZIP, RAR, 7z, and other archives like regular folders.
- **Quick Look Previews:** Press `Space` on any file for an instant preview.
- **100% Local & Private:** Zero telemetry, zero analytics, zero crash reporting. Your files and data never leave your PC.

## How to Use
1. **Launch:** Run `rustyfiles.exe` (or the built executable in `target\release\`).
2. **Navigate:** Click folders or use the address bar; open new tabs with `Ctrl+T`.
3. **Quick Preview:** Select any file and press `Space` to preview it without opening another app.
4. **Command Palette:** Press `Ctrl+Shift+P` (or `Ctrl+P`) to jump to any action or folder.
5. **Dual Pane:** Toggle split view from the toolbar or shortcut to copy/move files side-by-side.

## Building from Source (Windows)
1. Install [Rust](https://rustup.rs/) and Visual Studio C++ Build Tools (with Windows SDK).
2. Run:
   ```powershell
   cargo build --release
   ```
3. The executable will be generated at `target\release\rustyfiles.exe`.
