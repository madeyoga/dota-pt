# dota-pt

A quiet Dota 2 overlay for training habits, written in
[Blood](https://github.com/anomalyco/blood). The plan is in
[issue #1](https://github.com/madeyoga/dota-pt/issues/1).

So far it shows the live match clock, countdowns to the next rune and Wisdom Shrine,
your last hits against a goal, and your own game plan for your role. While heroes are picked,
it shows the best of your heroes for the picks so far. It is a small
transparent window that stays above the game. Clicks and keys go through it, except while you
add picks. An icon next to the Windows clock opens a normal window with your match history,
reviews and settings. There is no terminal window and nothing opens in a browser.

## Build it on Windows

Blood's Windows support is experimental. You need:

- LLVM 19 or newer, for `clang` and `lld-link`: `winget install LLVM.LLVM`
- Visual Studio Build Tools with the C++ workload and a Windows SDK
- Blood 0.0.27, from its [installer](https://github.com/anomalyco/blood/blob/v0.0.27/docs/windows-bootstrap.md#install-it)

Then double-click `build.cmd`, or run `.\build.cmd` in any window. It finds the Visual Studio
install that has the C++ tools, loads its settings and makes `dota-pt.exe`. To update, run
`git pull` first.

Quit dota-pt before you build it again: Windows does not replace a program that is running.

To run Blood yourself, such as `blood test`, use a window with those settings loaded, as below.

### "clang failed without a verifiable depfile"

Blood hides the compiler's own message here. One cause is having several Visual
Studio versions: Clang picks the newest, even if that one lacks the C++ tools,
and then finds no Windows headers. `build.cmd` takes care of that. To do it by hand, load the
settings of an install that has them, then run Blood in the same window:

```powershell
$vs = & "C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
cmd /k "call `"$vs\VC\Auxiliary\Build\vcvars64.bat`" && powershell"
```

## Run it

Double-click `dota-pt.exe`. The first time, its window opens on the Settings page:

1. Click **Add the file**. dota-pt finds Dota through Steam and adds its one file,
   `gamestate_integration_dota-pt.cfg`, to Dota's `gamestate_integration` folder. Files from
   other apps there are left alone, and **Remove the setup file** takes it out again.
2. Choose the role you usually play.
3. Add `-gamestateintegration` to Dota's launch options in Steam.
4. Set Dota's display mode to borderless window.
5. Close Dota completely and start it again. It reads the file only at startup.

After that only the overlay and the icon show. The window opens by itself again when the file
is missing or out of date. The clock dims while the game is paused. To stop the app, right-click
its icon and choose Quit.

Everything you can change is in `%APPDATA%\dota-pt`. After a change to `timers.toml` or `plan.toml`,
click **Reload** on the Settings page. After a change to `config.toml`, restart dota-pt.

| File | Holds |
|---|---|
| `config.toml` | Port, token, overlay positions, usual role and draft helper |
| `timers.toml` | Map timings and your own reminders |
| `plan.toml` | Your game plan, last-hit goals and the heroes you always play in one role |
| `matches\` | What happened in each match, one file per match |
| `pools.json`, `notes.json` | Your heroes per role and your answers in the review |
| `heroes.json`, `patches.json` | Downloaded from OpenDota |
| `portraits.json`, `faces.png` | Made from Valve's hero portraits, to read the picks from the screen and to click them |
| `pick-bar.png` | The top of the screen in the last hero selection where heroes were missed |

## Timers and your own reminders

The timings are in `timers.toml`. A line changes color 15 seconds before its time. When a patch moves a rune, edit the file and click
**Reload**; no new build is needed. Your own reminders go in the same file:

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

Dota does not tell apps which role you play, so you choose your usual role on the Settings
page. List a hero under `[heroes]` in `plan.toml` to always use one role for that hero.

- **Game plan:** each phase in `plan.toml` belongs to a role and shows its points for a
  few seconds when it starts. The file comes with an example for mid.
- **CS:** `96 / 119` means 96 last hits now, and 119 as the goal for this moment. Your number
  is amber while behind, from 2:00 on.
- **NW:** your net worth and the goal for this moment, such as `8.1k / 8.8k`.
- **GPM** and **XPM:** your gold and experience per minute so far.

Amber always means that something needs attention: a timer that is about to end, or a number
behind its goal.

The goals are the average of Immortal players in your role at that moment, stored in the
app. To use last-hit goals of your own, add them for a role in `plan.toml`, as the example
for carry does. A goal can be a range: `60 / 50-100` means at least 50 and ideally 100. After
5 saved matches in a role, your own goals rise to your recent average plus 5% when that is
higher. After your last goal, it continues with the Immortal average.

Dota sends net worth only to spectators, so dota-pt adds up your gold and the cost of your
items. It misses items on the courier and a used Moon Shard.

These lines show only in matches you play, not in ones you watch.

Games without a match ID, such as local bot games, and custom games are not saved.

## The window

Double-click the clock icon next to the Windows clock. After a match, the window opens on its review. Windows may keep a new icon behind
the `^` arrow; drag it out to keep it in view. Right-click the icon to go to one page, hide
the match overlay or quit. The window and the overlay are one app, and closing the window leaves
the overlay running. Starting `dota-pt.exe` again also opens the window.

| Page | Shows |
|---|---|
| History | Last-hit trend, your matches with the times of big items, and results per hero and role |
| Review | What to do better next time, after each match |
| Heroes | Your heroes compared for the picks so far, and each hero's best and worst matchups and teammates |
| Settings | Dota's setup and what it sends, your role and heroes, the overlays, reading the picks from the screen, imports, recording and your files |

The right end of the top row says what Dota is up to and how a download is going. Click it to go to
Settings.

**Move them** on the Settings page shows where both overlays go, and you drag them to
another place. **Use the standard places** puts them back.

### Keyboard

| Keys | Do |
|---|---|
| `Ctrl+1` to `Ctrl+4` | Open a page |
| `Tab`, `Enter` | Go to the next control, press it |
| `Alt+Left`, `Alt+Right` | Go to the older or newer review |
| `Up`, `Down`, or the first letters of a name | Move through an open list. `Enter` chooses, `Escape` closes it |
| `Left`, `Right` | Move through the matches in the graph. `Enter` opens the review |

### Import

dota-pt saves each match while it runs. The import on the Settings page adds older matches
and what only a replay knows. It uses your Dota friend ID to read your public matches from
[OpenDota](https://www.opendota.com), and needs **Expose Public Match Data** turned on in
Dota's options. The long number that Steam shows for your account works too. The import runs in the
background, and so does the download of hero results. **Stop** ends either one, and the matches read
so far are kept.

Each run lists your last 100 matches, reads up to 30 of them in detail, and asks OpenDota
to read up to 5 recent replays it has not read yet. Run it again to add more.

- Last hits, items, role and lane are known only for matches whose replay OpenDota has read.
- The role is OpenDota's estimate. To correct it, change `role` in the match's file.
- A lane counts as won or lost when one side had over 10% more gold in it at 10:00.
- Imported matches count toward your last-hit goals too.

### Hero comparison

When a hero selection starts, the board empties and the page opens in the window, without
taking you out of Dota. A double-click on the tray icon goes straight to it. Type the picks you
see: part of a name or its initials, such as `qop`, then Enter. Tab goes to the next field.
Without leaving Dota, click them in the [draft helper](#draft-helper).

Dota always tells dota-pt your own hero. Whether it sends the other picks while you play is not
certain: other apps report that All Pick leaves them out. Picks that do arrive are filled in,
and the Settings page says what Dota sent in the last hero selection. dota-pt can also
[read them from the screen](#read-the-picks-from-the-screen). It never looks up other players.

The roles of the enemies are guessed together, from the lanes each hero is seen in. The one in
your lane weighs in the reasons, so correct a role when you know better.

Save a list of heroes for each role with **Change your heroes** on this page, or under
**Your heroes** on the Settings page. The percentage compares your heroes with each other, from the
four things below. It does not predict the match: how strong the other picks are on their own is
left out, because it is the same for each of your heroes.

- Win rates at the rank you choose, from public matches. Divine and Immortal count as one.
- Matchups: how much more or less often the hero wins against each enemy than the strength of
  both suggests. They come from recent ranked All Pick matches near your rank. OpenDota does not
  say who met in lane.
- Teammates: the same for heroes on one team, from the same matches. A good teammate changes the
  result less than a good matchup, so it counts for less. When your team still has no disable or no
  tanky hero, the page says so and marks the heroes that bring it.
- Your own results, once you have 20 games on a hero in that role.

With few games, a matchup or teammate is moved toward no effect. **Download hero results** gets
all of this in about a minute. OpenDota limits how much can be downloaded in a day; when that is
used up, dota-pt keeps what it has and says so.

### Draft helper

While heroes are picked, a strip below Dota's pick bar shows the picks so far as portraits: enemies
in red, teammates in green, with a place for each one still missing. An enemy you will likely meet in
your lane has their role on the portrait. Below them are up to four of your heroes for your
usual role: the best estimate first, with the enemies and teammates it is good and weak with.
After you pick, it shows only your own hero. It needs the hero results, which you download on the
Settings page. You can hide it there without hiding the match overlay.

**Add picks** opens all heroes below the strip, in the same groups as in Dota:

- Type the start of a name, such as `em`, to turn off every hero with another name. When no name
  starts with it, initials such as `qop` or a later part of a name work too.
- Click a hero to add an enemy, and right-click to add a teammate. Point at one to see its name.
  With one hero left, `Enter` adds it as an enemy and `Shift+Enter` as a teammate.
- Click a portrait in the strip to remove that pick. In the grid, click it with the other button to
  change its side.
- **Done** closes the heroes, and so does `Escape` once the field is empty. They also close when
  the selection ends.

While the heroes are open, clicks there and everything you type go to dota-pt, so Dota's own keys,
such as push-to-talk, wait until you close them. Before and after, all of it goes to Dota, except
clicks within a few millimeters of the button. Use Dota in borderless window mode: in exclusive
fullscreen it minimizes when another window gets the keyboard. This reads nothing from Dota or from
the screen.

### Read the picks from the screen

This is off until you turn it on under Settings. While heroes are picked, dota-pt then takes a
picture of the top of Dota's window about twice a second and compares the portraits there with
Valve's own. It downloads those once, about 9 MB. It stops when the selection ends, so nothing is
taken during the match. It does not touch the game's process or memory, and no picture leaves
your computer.

Valve has neither allowed nor forbidden this. In 2023 it wrote that
["any application that reads data from the Dota client as you're playing games"](https://www.dota2.com/newsentry/3677788723152833273)
can get an account banned for good. Those bans were for programs that read hidden information
from the client, and this one sees only what is on your screen. But the wording is broad, so
the safest choice is to leave this off and click the picks in the draft helper.

- Dota has to be in borderless window mode, with nothing in front of the pick bar.
- A hero is filled in once two pictures in a row agree. A portrait that differs from the usual
  one, such as for an arcana, may not be recognized. Add that hero by hand.
- The Settings page says how many heroes were recognized in the last hero selection. When some
  are missing, dota-pt saves the picture as `pick-bar.png`. It can show player names.

### Review

Every line comes from a fixed rule and shows its numbers. Last hits are compared with your
goals. Items are compared with the times under `[[item]]` in `plan.toml`, or else with your
average on that hero. Power runes are checked for mid and Wisdom Shrines for supports.

A death is flagged when you were alone, well past the river, and your team had no vision of
the spot. dota-pt records that from your own minimap while you play, and never shows it
during the match. For deaths it did not record, it only checks that no teammate was fighting
at the time. A death that you mark as not a mistake no longer counts in the review. When you mark
most deaths of one kind that way, that kind is hidden. You can clear an answer again.

The table after each power rune shows only for roles that have a plan in `plan.toml`.

### Recording a match

**Start recording** on the Settings page also saves Dota's updates to a file, once a second,
for finding problems. It stops when you click **Stop recording** or quit. The file holds your
Steam name and ID, so look at it before sharing it.

## When there is no clock

The top of the Settings page says what Dota sends:

| Overlay | Settings page | Meaning |
|---|---|---|
| `Waiting for Dota` | `Dota has not sent anything ...` | Dota is not sending. Recheck the steps shown there |
| `Waiting for Dota` | `Dota has stopped sending updates ...` | Dota was closed, or it stopped sending |
| `Waiting for Dota` | `Refused an update ...` | Dota is sending, but the app refused it for the reason shown |
| No `CS` or `GPM` | `No last hits, GPM or XPM: ...` | The rest of that line says why, such as watching a match |
| `No match` | `Receiving updates from Dota: ...` | Connected, but no match is running |
| `Picking heroes` | `Receiving updates from Dota: hero selection` | The timers start with the match. The draft helper shows here instead when it is on and has hero results |

Outside a match, the overlay goes away 20 seconds after its text last changed, and comes back when
it changes again.

## When it does not start

A mistake in a settings file shows a message with the file and the line. If the app closes
without one, start it from PowerShell so that its errors go to a file:

```powershell
.\dota-pt.exe 2> errors.txt
```

## Notes

- `package.blood` pins the compiler version because Blood does not keep backward
  compatibility before 1.0.
- On Linux it needs a Wayland compositor with layer-shell, Clang 19 and `wgpu-native`
  v29 in `/usr/local`. The overlay is centered there: Blood ignores the position. There is no
  icon, so start dota-pt again to open the window, and quit from the Settings page.
