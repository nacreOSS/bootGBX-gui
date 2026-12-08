<h1 align="center">
bootGBX-gui
</h1>
<p align="center">
The GUI Launcher for bootGBX
</p>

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

## Note

This program was built for use in [bootGBX](https://github.com/nacreoss/bootGBX-iso.git) and is not meant to run standalone, though it should still be fine.
