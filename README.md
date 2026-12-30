# dota-pt

A quiet Dota 2 overlay for training habits, written in
[Blood](https://github.com/anomalyco/blood). The plan is in
[issue #1](https://github.com/madeyoga/dota-pt/issues/1).

So far it shows the live match clock, with countdowns to the next rune and the
next Wisdom Shrine, in a small transparent window that stays above the game, lets
clicks through and never takes focus.

## Build it on Windows

Blood's Windows support is experimental. You need:

- LLVM 19 or newer, for `clang` and `lld-link`: `winget install LLVM.LLVM`
- Visual Studio Build Tools with the C++ workload and a Windows SDK
- Blood 0.0.27, from its [installer](https://github.com/anomalyco/blood/blob/v0.0.27/docs/windows-bootstrap.md#install-it)

```powershell
blood test
blood build -o dota-pt.exe
```

### "clang failed without a verifiable depfile"

Blood hides the compiler's own message here. One cause is having several Visual
Studio versions: Clang picks the newest, even if that one lacks the C++ tools,
and then finds no Windows headers. Load the settings of an install that has them,
then build in the same window:

```powershell
$vs = & "C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
cmd /k "call `"$vs\VC\Auxiliary\Build\vcvars64.bat`" && powershell"
```

## Run it

```powershell
.\dota-pt.exe
```

It finds Dota through Steam and asks before it adds its one file,
`gamestate_integration_dota-pt.cfg`, to Dota's `gamestate_integration` folder.
Files from other apps there are left alone. Then:

1. Add `-gamestateintegration` to Dota's launch options in Steam.
2. Set Dota's display mode to borderless window.
3. Close Dota completely and start it again. It reads the file only at startup.

The clock dims while the game is paused. Stop the app with Ctrl+C in the terminal.
`.\dota-pt.exe --remove-setup` removes the file from Dota again.

The settings are in `%APPDATA%\dota-pt\config.toml`: the port, the token Dota sends
with each update, and the overlay position.

## Timers and your own reminders

The timings are in `timers.toml`, next to `config.toml`. A line changes color 15
seconds before its time. When a patch moves a rune, edit the file; no new build is
needed. Your own reminders go in the same file:

```toml
[[timer]]
name = "Clear wave for rune"
first = "5:30"
show = "0:20"
```

This shows from 5:10 to 5:30. The file explains the other options. Restart dota-pt
after a change.

## When there is no clock

| Overlay | Terminal | Meaning |
|---|---|---|
| `no data` | nothing after `Listening for Dota` | Dota is not sending. Recheck the three steps above |
| `no data` | `Rejected an update: ...` | Dota is sending, but the app refused it for the reason shown |
| `--:--` | `Receiving updates from Dota: ...` | Connected, but no match is running |

## Notes

- `package.blood` pins the compiler version because Blood does not keep backward
  compatibility before 1.0.
- On Linux it needs a Wayland compositor with layer-shell, Clang 19 and `wgpu-native`
  v29 in `/usr/local`. The overlay is centered there: Blood ignores the position.
