# dota-pt

A quiet Dota 2 overlay for training habits. The plan is in
[issue #1](https://github.com/madeyoga/dota-pt/issues/1).

So far it shows the live match clock in a small transparent window that stays
above the game, lets clicks through and never takes focus.

## Run it

1. `cargo run`. The first run prints two paths: the settings file, and a GSI file.
2. Copy the GSI file into `game/dota/cfg/gamestate_integration/` in the Dota 2
   install folder. Create the folder if it is missing.
3. Add `-gamestateintegration` to Dota's launch options, set the display mode to
   borderless window.
4. Close Dota completely and start it again. It reads the GSI file only at startup.

The clock dims while the game is paused. Stop the app with Ctrl+C in the terminal.

## When there is no clock

| Overlay | Terminal | Meaning |
|---|---|---|
| `no data` | nothing after `Listening for Dota` | Dota is not sending. Recheck steps 2 to 4 |
| `no data` | `Rejected an update: ...` | Dota is sending, but the app refused it for the reason shown |
| `--:--` | `Receiving updates from Dota: ...` | Connected, but no match is running |

`config.toml` holds the overlay position, the port and the token Dota sends with
each update. If you change the port or token, run the app again and copy the new
GSI file.

## Platforms

- **Windows 10/11:** needs the Rust MSVC toolchain and Visual Studio Build Tools.
- **Linux:** Wayland compositors with layer-shell, such as KDE, Sway and Hyprland.
  GNOME and X11 are not supported. Needs a Vulkan driver.

## Layout

- `crates/core`: settings, GSI listener and match state. No UI code.
- `crates/overlay`: the GPUI window and the `dota-pt` program.
- `blood/`: the same overlay in the Blood language, to compare the two.

Test with `cargo test --workspace`.
