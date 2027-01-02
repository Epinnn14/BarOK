<p align="center"><img src="docs/images/icon.png" width="96" alt=""></p>
<h1 align="center">BarOK</h1>
<p align="center">A calmer taskbar for Windows 11: a floating bar of glass, one pill in the middle that turns into what you need,<br>and a sidebar of your own at the edge of the screen.</p>
<p align="center"><a href="https://github.com/Epinnn14/BarOK/releases/latest"><b>⬇ Download for Windows</b></a></p>

![The bar at the bottom, with memory and disk in the pill, and the sidebar open at the right edge](docs/images/bar-and-sidebar.jpg)

## Get it in one minute

1. Download `barok.exe` from the [latest release](https://github.com/Epinnn14/BarOK/releases/latest).
2. Double-click it. Windows may warn that it does not know the program yet: choose *More info → Run anyway*.
3. Pick a look, then press **Install**. BarOK goes into your programs and starts with Windows.

Quit at any time and your normal taskbar comes back. Windows 11 on x64.

## What you get

- **The bar**: your apps, the date and weather, music, Wi-Fi, sound and battery, as islands you can drag around.
- **The pill**: music, timers, notifications, the volume, login codes to copy. With nothing to say it shows memory and disk.
- **Start**: in the middle of the screen, with Wi-Fi, Bluetooth, sound and the microphone on top, your pinned apps and files.
- **Home panel**: calendar, to-dos, sticky notes, notifications and what you copied. Connects to Google Calendar.
- **Sidebar**: a small tab at the edge with buttons for the apps, folders and websites you use most.
- **Sweep**: finds caches and leftover files that can go to the Recycle Bin, and shows what fills your disk.
- **Handy bits**: mute every microphone at once, close apps straight from Alt+Tab, reminders before events, Steam games,
  clipboard history with pictures (Win+V), screenshots that wait in the pill to be dragged anywhere.

## Make it yours

- **Themes**: Classic, Glossy, Frosted, Aurora, Sunset, Forest, Neon or Minimal, in one click.
- **Bar styles**: Glass, Cozy, Dock, Outline or Flat.
- **Wallpaper**: pick one with a click, use your own folder, or let it change every hour or day.
- **Edit the bar**: right-click it, choose *Edit the bar*, then drag, remove with × or add with +.
- **Share your look**: copy it as one line of text for a friend to paste.
- **Simple mode** keeps things uncluttered; switch it off under *Settings → General* to get the extras for people who code.

English, Bahasa Indonesia and 15 more languages, a dark and a light theme, and it saves battery when unplugged.

![Light theme: weather, home panel and Start](docs/images/light.jpg)

## Keys

| | |
|---|---|
| <kbd>Win</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>N</kbd> | home panel and notifications |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows; <kbd>Delete</kbd> closes one, <kbd>Shift</kbd>+<kbd>Delete</kbd> the whole app |
| <kbd>Win</kbd>+<kbd>Alt</kbd>+<kbd>S</kbd> | the sidebar |

Each of these can be handed back to Windows in the settings.

## Connecting Google Calendar

1. Open *Settings → Weather and accounts* in BarOK and press *Open*. Do this on a computer.
2. In Google Calendar, under *Settings for my calendars*, click your calendar.
3. Scroll to *Integrate calendar* and copy *Secret address in iCal format*.
4. Back in BarOK, press *Paste*. Your events show in the home panel and in reminders.

Keep that address to yourself. Google updates it every few hours, so a new event can take a while to show.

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

## Something wrong?

[Report a problem on GitHub](https://github.com/Epinnn14/BarOK/issues/new), or use *Settings → About → Report a problem*.
If the taskbar ever stays hidden, run `barok.exe --restore`. What BarOK did is in `barok.log` (*Settings → About → Log*).

Updates: BarOK asks this repository a few times a day and the pill tells you when a new version is there. Nothing installs
without your click.

## Build it yourself

With [Rust](https://rustup.rs) and the Visual Studio C++ build tools: `cargo build --release`, then
`target\release\barok.exe --install`. [CONTRIBUTING.md](CONTRIBUTING.md) has the rest: how it is built, how it works, how fast
it is, and how to help.

## Where BarOK comes from

BarOK is a modified version of [Smooth](https://github.com/fursonek/smooth) by the Smooth contributors: the design, the
interface and most of the code are theirs, and the history of their work is kept in this repository. BarOK changed the name
and files, so both can sit on one computer, and added the music island with [Aeri](https://github.com/grapedjuice/aeri), the
sidebar, sticky notes and reminders, Sweep (after [eay-sweep](https://github.com/Eay-Core/eay-sweep)), themes and bar styles,
the wallpaper page, the simple mode and installing from the welcome screen. Badges on apps, the Steam panel and muting every
microphone come from Smooth 0.7 by [fursonek](https://github.com/fursonek), as in
[Windows All-in-One Utility](https://github.com/rafatahmed210907/desktopsoftware-claude) (idea by
[phenomenal911](https://github.com/phenomenal911)). Every change is in the [CHANGELOG](CHANGELOG.md).

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE), like Smooth. `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0. What Sweep counts as junk, and its look, come
from [eay-sweep](https://github.com/Eay-Core/eay-sweep) by EAY Corp, MIT ([licence](docs/licenses/eay-sweep-MIT.txt)).

BarOK is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
