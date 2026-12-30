# dota-pt

A quiet Dota 2 overlay for training habits, written in
[Blood](https://github.com/anomalyco/blood). The plan is in
[issue #1](https://github.com/madeyoga/dota-pt/issues/1).

So far it shows the live match clock, countdowns to the next rune and Wisdom Shrine,
your last hits against a goal, and your own game plan for your role. It is a small
transparent window that stays above the game, lets clicks through and never takes
focus.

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

Everything you can change is in `%APPDATA%\dota-pt`. Restart dota-pt after a change.

| File | Holds |
|---|---|
| `config.toml` | Port, token, overlay position and usual role |
| `timers.toml` | Map timings and your own reminders |
| `plan.toml` | Your game plan, last-hit goals and the heroes you always play in one role |
| `matches\` | What happened in each match, one file per match |
| `history.html` | The match history page, rebuilt by `--history` and `--import` |

## Timers and your own reminders

The timings are in `timers.toml`. A line changes color 15 seconds before its time. When a patch moves a rune, edit the file; no new build is
needed. Your own reminders go in the same file:

```toml
[[timer]]
name = "Stack camp"
first = "3:53"
show = "0:20"
role = "hard-support"
```

This shows from 3:33 to 3:53, and only when you play hard support. Leave `role` out
to show it in every role.

## Role, game plan and last-hit goals

Dota does not tell apps which role you play. dota-pt asks for your usual role once.
Change it with `.\dota-pt.exe --role carry`, or list a hero under `[heroes]` in
`plan.toml` to always use one role for that hero.

- **Game plan:** each phase in `plan.toml` belongs to a role and shows its points for a
  few seconds when it starts. The file comes with an example for mid.
- **Last hits:** `CS 26/30` means 26 now and 30 needed by now to stay on course for the
  next goal. It is amber while behind. The goals in the file are starting points. After
  5 saved matches in a role they become your own recent average plus 5%.

Games without a match ID, such as local bot games, and custom games are not saved.

## Match history

```powershell
.\dota-pt.exe --history
```

This opens a page in your browser with your last-hit trend, results per hero and role,
and item times. You can filter it by role, hero, patch and number of matches. The page
is a file on your computer and sends nothing anywhere.

dota-pt saves each match while it runs. To add older ones:

```powershell
.\dota-pt.exe --import
```

This asks for your Dota friend ID the first time and reads your public matches from
[OpenDota](https://www.opendota.com). It needs **Expose Public Match Data** turned on in
Dota's options. Each run lists your last 100 matches and reads up to 30 of them in
detail, so run it again to add more.

- Last hits, items, role and lane are known only for matches whose replay OpenDota has read.
- OpenDota knows the lane, not the role. dota-pt guesses that the player with the most
  last hits in a lane is the core. To correct it, change `role` in the match's file.
- A lane counts as won or lost when one side had over 10% more gold in it at 10:00.
- Imported matches count toward your last-hit goals too.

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
