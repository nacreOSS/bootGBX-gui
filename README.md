# bootGBX-gui

A controller-first fullscreen game library for BootGBX. It runs as a Wayland app inside Cage, launches mGBA as a second Cage app, and returns to the library when mGBA exits. It also supports keyboard and mouse input. Per-game playtime is shown in the library and saved to the persistent data directory.

## Build

Install Rust and SDL2 development files, then build with:

```sh
cargo build --release
```

The binary is `target/release/bootGBX-gui`. SDL2 is already a runtime dependency of the ISO's `mgba-sdl` package.

## Run

```sh
BOOTGBX_DATA_DIR=/path/to/bootgbx-data cage -- ./target/release/bootGBX-gui
```

`BOOTGBX_DATA_DIR` should contain `games/` and `saves/`. Defaults to `~/.local/share/bootgbx` when not set. The emulator executable can be overridden with `BOOTGBX_EMULATOR` (default: `mgba`).

## Controls

- **Gamepad:** D-pad to move, South/A to open or confirm, East/B to go back, shoulder buttons to switch Library/Saves, and LT/RT triggers to change pages. Hold Start + Select for 650 ms during a game to exit cleanly.
- **Keyboard:** arrows, Page Up/Down, Enter/Space, Escape, Tab, and F5 to refresh.
- **Mouse:** click a game, tab, save row, or launch option.
