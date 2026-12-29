<p align="center"><img src="docs/images/icon.png" width="96" alt=""></p>
<h1 align="center">BarOK</h1>
<p align="center">A shell for Windows 11: a floating bar of glass islands, and one pill that grows into whatever you need.</p>
<p align="center">My own copy of <a href="https://github.com/fursonek/smooth">Smooth</a>, built from source on my own computer.</p>

![Dark theme: quick settings, home panel and Start above the bar](docs/images/dark.jpg)

BarOK takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program
written in Rust, drawn by the compositor that Windows itself uses. No browser engine, no background service, no account.

> **State: 0.6, early.** BarOK is Smooth 0.6.0 under another name, with its own icon, a music island with what plays next, a power button
> and updates off at first. It runs, and it is
> careful with your taskbar, but it is young, so expect rough edges. `barok --try` starts it next to the normal taskbar and changes nothing.


## What it does

**The bar** has one island per thing: apps, date and weather, memory, processor, disks, network, AI plan limits, GitHub
activity, screen time, wallpaper, Sweep. Drag islands and apps to reorder them. Icons grow under the pointer, windows show live
previews that can be dragged to where the window should go, a program that wants you turns amber. It appears on every
screen, at the bottom or at the top, and always in the middle, whatever is on it. It can hide by itself, always or only
while a window reaches it: touch the edge of the screen and it comes out from under the pointer, spreading to both
sides.

Hover over a player on the bar to play, pause or skip tracks from its window preview. BarOK shows the controls the
player offers to Windows when it can match the app to a single media session. Turn off *Settings → Home panel → Music*
to hide these controls.

**The sidebar** sits behind a small tab at the right edge of the screen, like Samsung's edge panel: a column of buttons for the
apps, folders and websites you want at hand, and for Sweep, a screenshot, the clipboard or locking the computer. Its + button adds
one, a right click moves or removes it, Win+Alt+S opens it from the keyboard, the tab can be dragged anywhere along the edge, and
*Settings → Sidebar* switches it off or sets another shortcut.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a
notification, a volume change, a microphone or camera in use, a login code to copy. With nothing else to say it shows memory and
disk C:, and a click opens Sweep. Otherwise, or with a click on the date, it becomes the home panel:

- player with seeking, timer and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program;
- to-do list, notifications, calendar. “Dentist at 3 pm tomorrow” is enough to add an event;
- two sticky notes above the calendar, each of which can be pinned to a day, which then gets a line in its colour.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key: apps, Steam games, settings, files, sums, a few words with a meaning
of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it.

**Alt+Tab** shows live windows. Type to filter, press a number to jump, Delete to close.

**AI plan limits** of all your accounts are one small mark on the bar, a ring for each that empties as the plan is used,
quiet until little is left. A click shows how much of every limit is left, when it starts over, and whether it will last at
this pace. The numbers come from what other programs keep on your computer: [T3 Code](https://github.com/pingdotgg/t3code)
(every account you use in it), the Claude app, Claude Code, Codex, or [any file or address of your own](#limits-from-anywhere).

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. Off until you switch it on under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth, sound output, a volume for every app, brightness (external monitors too), power
mode, colour picker, night light, and the icons other programs keep in the notification area.

![Light theme: weather, home panel and Start](docs/images/light.jpg)

Colours follow the wallpaper. There is a dark and a light theme, keyboard control everywhere, names and values for screen readers,
and no movement when Windows is told to show no animations.

**Languages:** English, Čeština, Deutsch, Español, Français, Italiano, Magyar, Polski, Português, Tiếng Việt, Türkçe, Русский, 日本語,
简体中文, 繁體中文 and 한국어. BarOK follows the display language of Windows, or the one you choose under *Settings → General*. A better word
or another language is [a small change](CONTRIBUTING.md#languages).

| Keys | |
|---|---|
| <kbd>Win</kbd> or <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>N</kbd> | notifications in the home panel |
| <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | volume of each app, and where the sound goes |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus the first notification-area icon in quick settings. Use the arrows to choose one and <kbd>Shift</kbd>+<kbd>F10</kbd> or the Menu key to open its menu |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| middle click on an app | new window by default. Turn on *Settings → Bar → Apps → Middle-click to close an app* to close all its windows instead |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |

Each of these can be handed back to Windows in the settings.

Turn on *Settings → Bar → Floating panels* to open Start, search, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

To show the bar on the main monitor alone, turn off *Settings → Bar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen.

Turn on *Settings → Bar → Islands → Show desktop* for a button in the corner that works like <kbd>Win</kbd>+<kbd>D</kbd>.
Click it to show the desktop and click again to bring your windows back. Drag it along the bar to move it.

To keep a notification-area icon on the bar, open quick settings and choose *Pin icons* beside *In the background*.
You can also use *Settings → Bar → Tray icons*. Pinned icons appear together while their apps are running.
Drag the group to move it. When space runs out, select the count to see the rest in quick settings.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When BarOK quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts BarOK again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `barok --restore`.

## Getting it

BarOK is built from this code on your own computer, so you know exactly what runs. You need Windows 11 on x64,
[Rust](https://rustup.rs) and the Visual Studio C++ build tools (the "Desktop development with C++" part of the installer). Then:

```
cargo build --release
target\release\barok.exe --try        beside the Windows taskbar, no keys taken
target\release\barok.exe              the real thing
target\release\barok.exe --install    copies it to your programs, with a shortcut, and starts it with Windows
```

The first build takes a few minutes. If you would rather not build it, every release under
[Releases](https://github.com/Epinnn14/BarOK/releases) has `barok.exe` for Windows 11 on x64, a zip with the licence beside it,
and `SHA256SUMS.txt` to check both. Each push to GitHub also builds `barok.exe` under *Actions*.

`--quit` ends it, and `--uninstall` (or *Installed apps* in Windows) removes it, with everything it added elsewhere. Settings, to-dos and the rest live in
`%LOCALAPPDATA%\BarOK`; `config.toml` can be edited by hand. What BarOK did and what went wrong is in `barok.log` there
(*Settings → About → Log*): starts, updates, crashes, game mode, the connection to Aeri, never a title, a name or an address. They are only deleted if you say so. If the taskbar ever stays hidden,
`barok.exe --restore` brings it back. After a restart the Windows taskbar stays out of sight until BarOK is there, and `--install`
takes away the few seconds Windows waits after signing in before it starts programs.

So far it has run on one build of Windows, 26300.

**Updates** are off at first. Turn on *Settings → About → Look for new versions* and BarOK asks this repository, and only this one, whether
there is a newer release; *Update now* then brings it, checked against the sum GitHub keeps. Nothing is installed without that click.

## What it costs

Measured on Smooth 0.6 by its authors. Release build, Ryzen 7 9800X3D, Radeon RX 7900 XTX, Windows 11 build 26300, December 2026:

| | |
|---|---|
| Program file | 4.2 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays.

## Privacy

There is no telemetry and no account. Nothing talks to the network until you switch it on:

| | |
|---|---|
| New versions | nothing about you or your computer, to [GitHub](https://github.com/Epinnn14/BarOK/releases) |
| Weather | what you type to find your town, then its coordinates, to [Open-Meteo](https://open-meteo.com) |
| GitHub activity | your public contributions page, once you enter a user name; with GitHub's command line signed in, your own account through it (contributions, repositories, pull requests, issues, unread notifications) and your picture from GitHub's picture server. BarOK never sees the password or the token |
| Calendars | the `.ics` addresses you add |
| AI plan limits | the `https://` addresses you add, if any |
| Sweep | nothing: it reads the names and sizes of folders on this computer, and moves only what you choose to the Recycle Bin |
| Up next | while the music panel is open, BarOK listens to Aeri at `127.0.0.1:26540` (once *Stream Deck* is on in Aeri) and fetches the covers of the songs from YouTube's picture servers, nothing else |

Login codes are found by looking at notifications on your computer, stay there, and are never written to the disk unless you
pin one. The clipboard list, pictures included, is a folder on your computer and nothing else. It can be switched off, and
leaves out what password managers mark as private. AI plan limits come from files T3 Code, the Claude app and Codex keep on
your computer and from the status line of Claude Code, which you can connect and disconnect in the settings; BarOK never
signs in anywhere for them. The pictures of people in notifications come from the list of notifications Windows keeps, which
is only read while the home panel, the pill or login codes need it.

## Limits from anywhere

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again every few minutes.

## Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light and casting have no public interface, so those tiles open the page Windows has for them.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, so the Windows key and
  Alt+Tab behave as usual there.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: touch screens, input method editors, games in exclusive full screen, ARM64.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.

## Where BarOK comes from

BarOK is a modified version of [Smooth](https://github.com/fursonek/smooth) by the Smooth contributors. The design, the interface and
almost all of the code are theirs; the history of their work is kept in this repository. What changed here:

- the name, the program file (`barok.exe`), the data folder (`%LOCALAPPDATA%\BarOK`) and the names Windows sees, so BarOK and
  Smooth can sit on the same computer without touching each other's settings;
- a new icon and mark: the bar, with the pill rising out of it;
- looking for new versions is off at first, and new versions come only from this repository;
- an island for music, whose panel shows the songs that come next in [Aeri](https://github.com/grapedjuice/aeri), plays one
  of them with a click, and opens the player;
- Wi-Fi, sound and battery on an island of their own, with the time the battery has left and a warning when it runs low, and
  the clock island with only the date and the time;
- like, repeat and shuffle for Aeri in the music panel, and song titles without "(Official Video)";
- the GitHub island of its owner, whose panel lists the latest commits in the repositories on this computer and, with GitHub's
  command line signed in, the whole account: private contributions, repositories, pull requests, issues and notifications; Roblox
  among the games the bar steps aside for;
- a power button at the end of the bar, and a bar without usage gauges out of the box, which hides until the pointer reaches
  the bottom of the screen or the Windows key is pressed;
- a sidebar at the right edge with buttons of your own for apps, folders, websites and actions;
- Sweep, after [eay-sweep](https://github.com/Eay-Core/eay-sweep): memory and disk C: in the pill, and a panel with the space on
  the disk and the caches and build folders that can go to the Recycle Bin;
- `--install` always starts it with Windows;
- the Discord announcement and the promotional film are gone.

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE), like Smooth. `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0. What Sweep counts as junk, and its look, come
from [eay-sweep](https://github.com/Eay-Core/eay-sweep) by EAY Corp, MIT ([licence](docs/licenses/eay-sweep-MIT.txt)).

BarOK is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
