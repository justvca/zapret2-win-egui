# Zapret 2 GUI

A small native Windows front-end for the Flowseal zapret 2 assets in this
folder (`bin/`, `lists/`, `lua/`, `utils/` and the `general*.bat` strategies).
It is built with Rust + `egui`/`eframe` and drives `winws2.exe` and the
`zapret` Windows service directly.

## Requirements

- Windows 10/11 (no extra runtime components required)
- Rust 1.83 or newer
- A working linker: Visual Studio Build Tools (MSVC) or a MinGW-w64 toolchain
  (`x86_64-pc-windows-gnu`)

## Run

Place the GUI next to the zapret assets and start it from that folder:

```powershell
cargo run --release --target x86_64-pc-windows-gnu
```

The app asks for administrator rights through UAC. Accept the prompt; without
elevation the dashboard still opens in limited mode, but installing the
service and changing system settings will fail. For UI-only development,
`ZAPRET2_NO_ELEVATE=1` skips the UAC relaunch.

The executable is produced at:

```text
target/x86_64-pc-windows-gnu/release/zapret2-gui.exe
```

It can be copied next to `bin/`, `lists/`, `lua/`, `utils/` and the `.bat`
strategies, or run from the repository root. `build.rs` generates and embeds
the executable icon with `winres`; no extra DLL needs to be shipped with it.

## Interface

The window uses a fixed, undecorated `980 × 650` layout with a custom 32 px
title bar (`—` minimize, `✕` immediate exit), a 206 px sidebar with painted
16×16 navigation icons, the `• Администратор` / `• UAC` indicator and the
`Ресурсы Flowseal 2.0.0` caption. Closing the window always exits the
process immediately.

- **Dashboard (Главная)** – compact status dots for `winws2`, the Windows
  service, Game Filter and IPSet; strategy picker; install/reinstall/delete
  service actions; outline `Открыть папку` button using `explorer.exe`; and the
  `Журнал событий` event log.
- **Settings (Настройки)** – compact sections for `Game Filter` (`Выкл`,
  `TCP + UDP`, `TCP`, `UDP`, standard ports `1024-65535`), `Фильтр IPSet`
  (`Список`, `Выкл`, `Все IP`), `YouTube WS`, per-user Windows autostart
  (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`), and active fake
  replacement (`ACTIVE_DISCORD_UDP.bin` / `ACTIVE_GAME_UDP.bin`) with
  `Обновить`.
- **Tests & Diagnostics (Тесты и диагностика)** – maintenance actions (update
  lists/hosts, diagnostics with expand/collapse checks, TCP timestamps,
  Discord cache cleanup, stop conflicting services) and the accelerated
  strategy auto-tester. The tester switches between `HTTP + ping` and
  `DPI Checker` (`220 × 28` toggle), supports `Только выбранная`, shows an
  `X/N` counter without a progress bar, checks up to 16 targets concurrently
  with 2-second HTTP/ping timeouts and fail-fast after 3 consecutive failures
  without a success, and renders 52 px report rows with full-row hover.

## Strategy parsing and settings

Each `general*.bat` is parsed from its caret-continued `winws2.exe` command.
Placeholders are expanded with absolute paths:

- `%BIN%`, `%LISTS%`, `%LUA%`, `%~dp0`
- `%GameFilterTCP%`, `%GameFilterUDP%`, `%GameFilter%`
- `%YoutubeWSOptions%`, `%YoutubeWSProfile%` (built from the selected YouTube WS
  mode exactly like `service.bat`)

`service.bat` is ignored on purpose; the GUI installs its own `zapret`
service (and migrates/removes the legacy `zapret2` name).

Settings are stored in `gui_data/settings.json` next to the assets; the folder
is created on the first save. Game Filter and YouTube WS choices are mirrored
into `utils/game_filter.enabled` / `utils/youtube_ws.enabled` so the original
`.bat` scripts and this GUI stay consistent. Legacy settings fields are still
accepted when deserializing old files but ignored.

## Notes

- Quick launch starts `winws2.exe` hidden (`CREATE_NO_WINDOW`) and stops it with
  `taskkill`. The auto-tester always stops the process with its process guard
  when a strategy finishes, fails fast or the test is cancelled.
- IPSet updates back up the previous list to `lists/ipset-all.txt.backup` and
  update the filter mode from the saved settings.
- Hosts updates save `hosts.bak` and replace only the block managed by the GUI
  (markers plus mappings for Flowseal domains); unrelated user lines stay.
- The strategy list is read on startup.
