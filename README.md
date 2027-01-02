<p align="center"><img src="docs/images/icon.png" width="96" alt=""></p>
<h1 align="center">BarOK</h1>
<p align="center">My own shell for Windows 11: a floating bar of glass islands, a pill that grows into whatever you need,<br>and a sidebar of your own at the edge of the screen.</p>
<p align="center">
  <a href="https://github.com/Epinnn14/BarOK/releases/latest"><b>Download for Windows</b></a> ·
  <a href="#what-it-does">What it does</a> ·
  <a href="#getting-it">Getting it</a> ·
  <a href="#privacy">Privacy</a>
</p>

![The bar at the bottom, with memory and disk in the pill, and the sidebar open at the right edge](docs/images/bar-and-sidebar.jpg)

BarOK takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program written in
Rust, drawn by the compositor that Windows itself uses. No browser engine, no background service, no account. It started as
a copy of [Smooth](https://github.com/fursonek/smooth) and grew from there into something made for my own day: a laptop for
work, school and games, where a quiet screen matters as much as having everything one click away.

> **State: 0.1.5, young.** It runs every day on my laptop and is careful with your taskbar, but it has been tried on one
> computer, so expect rough edges. `barok --try` starts it next to the normal taskbar and changes nothing.

## What it does

**The bar** has one island per thing: apps, date and weather, music, Wi-Fi, sound and battery, a power button, GitHub
activity, AI plan limits, screen time, Sweep and more. Drag islands and apps to reorder them, or right-click the bar and choose
*Edit the bar*: a × takes an island off, + in the pill adds one. Icons grow under the pointer,
windows show live previews that can be dragged to where the window should go, and a program that wants you turns amber. It can
stay, hide while a window reaches it, or hide always until the pointer touches the bottom of the screen or the Windows key is
pressed. It appears on every screen, at the bottom or at the top.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a
notification, a volume change, a microphone or camera in use, a login code to copy. With nothing else to say it shows two small
rings, memory and disk C:, and a click opens **Sweep**.

**Sweep**, after [eay-sweep](https://github.com/Eay-Core/eay-sweep), shows where the space on the disk goes and how much memory is
in use, and finds the caches and build folders that tools make again when they need them: Windows Temp, browser caches, npm,
pip and Cargo caches, `node_modules`, Rust `target/` and more. Choose what can go and it moves to the Recycle Bin after one more
click, so nothing is lost for good. It looks by itself a little after the laptop starts or wakes, never while a game runs, and
remembers what it found. Windows, programs and folders with keys are never touched, and only names and sizes are read.

**The sidebar** sits behind a small tab at the edge of the screen, like Samsung's edge panel: a column of buttons for the apps,
folders and websites you want at hand, and for Sweep, a screenshot, the clipboard, Task Manager or locking the computer. Its +
button adds one, a right click moves or removes it, <kbd>Win</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> opens it from the keyboard (or any
shortcut you choose), and the tab can be dragged anywhere along the edge, or across to the other side.

**Badges on apps**: an app on the bar shows how many of its notifications wait, and the badge it gives itself (Discord,
Telegram). While something downloads or copies, a ring around its icon fills up.

**Mute every microphone** with one click before a meeting, from quick settings, the sidebar or search; the bar shows it.

**Steam games** have a panel of their own: the covers of what is installed and what you played lately, a click to play.

**The home panel** opens from the date or with <kbd>Win</kbd>+<kbd>N</kbd>:

- player with seeking, timer and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program;
- to-do list and notifications;
- a calendar. “Dentist at 3 pm tomorrow” is enough to add an event, and days with something on them get a line;
- two sticky notes above it, yellow and pink as on a corkboard. Pin one to a day and give it a time on a clock face, and that
  day gets a line in the note's colour;
- your Google Calendar too ([how to connect it](#connecting-google-calendar)); the panel offers the way there.

**Reminders** come as a card at the top right of the screen, 30 minutes before an event or a note with a time (or 15, or an
hour, or never), with *In 5 minutes* and *Dismiss*.

**Music** has an island of its own: the cover, the title and a key to play or pause. Its panel shows the player and, with
[Aeri](https://github.com/grapedjuice/aeri), the songs that come next, with like, repeat and shuffle. Song titles from video sites
lose “(Official Video)” and the like.

**GitHub** has an island with today's contributions. Its panel shows the grid of the year, the latest commits in the repositories
on this computer and, once GitHub's own command line is signed in, the whole account: private contributions, repositories, open
pull requests and issues, and unread notifications. It is there for people who write code: turn off *Simple mode* under
*Settings → General*, add the island, put your name under *Settings → Weather and accounts*, and your folder as `repos` under
`[feeds]` in `config.toml`.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key, always in the middle of the screen, with Wi-Fi, Bluetooth, sound and the
microphone (mute, or choose which one records) at the top, then your pinned apps and recent files: apps, Steam games, settings, files, sums, a few words with a meaning
of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it.

**Alt+Tab** shows live windows. Type to filter, press a number to jump. Close the chosen window with its × or Delete, or the
whole app with a right click on the × or Shift+Delete, without letting go of Alt.

**AI plan limits** of all your accounts are one small mark on the bar, a ring for each that empties as the plan is used,
quiet until little is left. A click shows how much of every limit is left, when it starts over, and whether it will last at
this pace. The numbers come from what other programs keep on your computer: [T3 Code](https://github.com/pingdotgg/t3code)
(every account you use in it), the Claude app, Claude Code, Codex, or [any file or address of your own](#limits-from-anywhere).

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. Off until you switch it on under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth, sound output, a volume for every app, brightness (external monitors too), power
mode, colour picker, night light, and the icons other programs keep in the notification area.

![Light theme: weather, home panel and Start](docs/images/light.jpg)

**Themes**: Classic, Glossy, Frosted, Aurora, Sunset, Forest, Neon and Minimal set the colour, the glass and its finish
(clear, glossy, matte or aurora) and the motion in one click, in the welcome screen or under *Settings → Appearance*, and each part can still be changed on its own.

**Bar styles**: Glass, Cozy, Dock, Outline and Flat change the corners of the islands, the room between them and the line
around them, under *Settings → Bar → Style*, or one by one.

**Simple mode**, on for a new copy, leaves out what is there for people who write code (GitHub, AI limits, the processor and
memory gauges). *Settings → General* turns it off.

**Share and keep**: copy your look as one line of text (`barok-look …`) for a friend to paste, back up all the settings to
a file in Documents, and find any setting with the search box above the pages of the settings.

**Wallpaper** has a page of its own in the settings: pick one of your pictures with a click, choose a folder, and let it
change by itself every hour or every day.

Colours follow the wallpaper. There is a dark and a light theme, keyboard control everywhere, names and values for screen readers,
and no movement when Windows is told to show no animations.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**Languages:** English, Bahasa Indonesia, Čeština, Deutsch, Español, Français, Italiano, Magyar, Polski, Português, Tiếng Việt, Türkçe, Русский, 日本語,
简体中文, 繁體中文 and 한국어. BarOK is in English until you choose another language under *Settings → General*. A better word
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
| <kbd>Win</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | the sidebar; another shortcut can be set under *Settings → Sidebar* |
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

## Connecting Google Calendar

BarOK reads your calendar through its secret address, so there is no Google sign-in and nothing is ever written to it.

1. Open *Settings → Weather and accounts* in BarOK (or *Connect Google Calendar* under the calendar in the home panel) and
   press *Open*. Google Calendar's settings open in your browser. Do this on a computer: the phone app does not have them.
2. On the left, under *Settings for my calendars*, click your calendar.
3. Scroll down to *Integrate calendar* and copy *Secret address in iCal format*.
4. Back in BarOK, press *Paste*. Its events show in the home panel, with lines under busy days, and in reminders.

Keep that address to yourself: whoever has it can see your events. Google updates it every few hours, so a new event can take
a while to show. To disconnect, press *Remove* next to it in the same place. Outlook and Apple calendars work the same way with
their own .ics address.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When BarOK quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts BarOK again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `barok --restore`.

## Getting it

You need Windows 11 on x64.

**Download.** Every [release](https://github.com/Epinnn14/BarOK/releases/latest) has `barok.exe`, a zip with the licence beside it,
and `SHA256SUMS.txt` to check both. Windows may say it does not know the program, because it is not signed; *More info → Run
anyway* starts it. A double click is enough: the welcome screen asks how it should look, and its *Install* button puts BarOK in
your programs and starts it with Windows. No terminal needed. Or, in a terminal in the folder where it is:

```
barok.exe --try        beside the Windows taskbar, no keys taken
barok.exe --install    copies it to your programs, with a shortcut, and starts it with Windows
```

**Or build it** from this code on your own computer, so you know exactly what runs. You need [Rust](https://rustup.rs) and the
Visual Studio C++ build tools (the "Desktop development with C++" part of the installer):

```
cargo build --release
target\release\barok.exe --try
target\release\barok.exe --install
```

The first build takes a few minutes. Each push to GitHub also builds `barok.exe` under *Actions*.

`--quit` ends it, and `--uninstall` (or *Installed apps* in Windows) removes it, with everything it added elsewhere. Settings, to-dos and the rest live in
`%LOCALAPPDATA%\BarOK`; `config.toml` can be edited by hand. What BarOK did and what went wrong is in `barok.log` there
(*Settings → About → Log*): starts, updates, crashes, game mode, the connection to Aeri, never a title, a name or an address. They are only deleted if you say so. If the taskbar ever stays hidden,
`barok.exe --restore` brings it back. After a restart the Windows taskbar stays out of sight until BarOK is there, and `--install`
takes away the few seconds Windows waits after signing in before it starts programs.

So far it has run on one build of Windows, 26300.

**Updates**: a few times a day BarOK asks this repository, and only this one, whether there is a newer release, and the pill
says so when there is (*Settings → About → Look for new versions* turns that off); *Update now* then brings it, checked against the sum GitHub keeps. Nothing is installed without that click.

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
| Notes and reminders | nothing: sticky notes, their days and times stay in `%LOCALAPPDATA%\BarOK` |
| Sidebar | nothing: its buttons open what you put on them |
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
- new versions come only from this repository, and nothing is installed without a click;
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
- a sidebar at either edge with buttons of your own for apps, folders, websites and actions, and a shortcut of your own;
- two sticky notes for the calendar with a clock face for their time, lines under busy days, reminders at the top right of the
  screen, and a way to Google Calendar;
- Sweep, after [eay-sweep](https://github.com/Eay-Core/eay-sweep): memory and disk C: in the pill, and a panel with the space on
  the disk and the caches and build folders that can go to the Recycle Bin;
- from Smooth 0.7 by [fursonek](https://github.com/fursonek), whose widgets also live in
  [Windows All-in-One Utility](https://github.com/rafatahmed210907/desktopsoftware-claude) (idea by
  [phenomenal911](https://github.com/phenomenal911)), all GPL-3.0: badges and download rings on apps, and the Steam games panel;
  muting all microphones at once;
- `--install` always starts it with Windows;
- the Discord announcement and the promotional film are gone.

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE), like Smooth. `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0. What Sweep counts as junk, and its look, come
from [eay-sweep](https://github.com/Eay-Core/eay-sweep) by EAY Corp, MIT ([licence](docs/licenses/eay-sweep-MIT.txt)).

BarOK is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
