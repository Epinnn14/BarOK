# Changes

What is under a version here becomes the text of its release, and what the program shows before it updates. So it is written for
those who use BarOK: what they will notice, in plain words.

BarOK starts from Smooth 0.6.0 and counts its own versions from 0.1. The entries from 0.6.0 down are Smooth's, by the Smooth
contributors, with the name changed.

## 0.1.7

### New

- Start always opens in the same place, in the middle of the screen just off the bar, instead of growing out of the pill
  wherever it is. At its top are four tiles: Wi-Fi, Bluetooth, sound and the microphone. The microphone tile mutes every
  microphone, and its arrow chooses which one Windows records from.
- Start is simpler: the pins and recent files, without the list of every app below them (search still finds every app).
  *Settings → Start and search → Show all apps* brings the list back.
- Themes: Classic, Glossy, Frosted, Aurora, Sunset, Forest, Neon and Minimal set the colour, the glass, its finish and the
  motion in one click, in the welcome screen and at the top of *Settings → Appearance*, with the colour right under them.
  Each part can still be changed on its own.
- A finish for the glass: clear as it was, glossy with a shine on its top half, matte, or aurora, lit in two colours.
- Styles for the bar under *Settings → Bar → Style*: Glass (as it was), Cozy (softer corners), Dock (islands joined into
  one bar), Outline (a line in the accent colour) and Flat (square, close together, no line). The corners, the room between
  the islands and the outline can also be chosen one by one.
- Bahasa Indonesia, under *Settings → General → Language*. BarOK is in English until another language is chosen; it no
  longer follows the language of Windows by itself.
- Find a setting: a search box above the pages of the settings shows only the pages that have it.
- Share your look: *Copy my look* puts theme, colour, finish and bar style in one line of text (`barok-look …`) to send
  to a friend, who pastes it in the same place. After a theme or a bar style, *Undo* goes back to the look from before.
- Back up the settings into a file in Documents, and take them from such a file on another PC, under *Settings → About*.
- Save battery, on at first: without the charger the glass shows a blurred wallpaper instead of live glass, and nothing
  moves. *Settings → Appearance* turns it off.
- New versions are looked for at first, and the pill says when one is there; nothing is installed without a click.
- *Report a problem* under *Settings → About* opens BarOK's issues on GitHub.
- Install from the welcome screen: a copy started straight from Downloads has an *Install* button, which puts BarOK in your
  programs and starts it with Windows. No terminal needed.
- Simple mode, on for a new copy: no GitHub, AI limits, processor or memory gauges, and none of their settings. A new copy
  also starts without anything of mine: no GitHub account, no code folder, and a sidebar with Downloads, Documents and
  Pictures. *Settings → General → Simple mode* turns it off; a copy from before stays as it was.
- Edit the bar on the bar itself: right-click the bar and choose *Edit the bar*, or use the button under *Settings → Bar*.
  The bar stays out, every island that can go has a ×, and the pill has + to add one and *Done*. Dragging still moves them.
- A Wallpaper page in the settings: pictures to choose from with one click, a picture of your own from anywhere on the
  PC, a folder of your own, and a wallpaper that changes by itself every hour or every day.

## 0.1.6

### New

- Apps on the bar show how many of their notifications wait, in a red bubble, and the badge a program puts on its button
  (Discord, Telegram and others do). While a browser downloads or Explorer copies, a ring around its icon fills up: amber when
  paused, red when it failed. *Settings → Bar → Badges on apps* turns it off.
- Mute every microphone at once, for meetings: *Mute mics* in quick settings, the *Microphones* button for the sidebar, or
  search for it. The pill says so, and the bar shows a crossed microphone while they are muted.
- Close apps straight from Alt+Tab: the chosen window has a × (the pointer chooses too), and Delete still closes it. A right
  click on the ×, or Shift+Delete, closes every window of that app.
- A bin next to the Stash and Notifications tabs of the home panel clears them in one click, without scrolling to the end
  of the list. Pinned things in the stash stay.
- Connecting Google Calendar is a guided step now: *Settings → Weather and accounts* shows the four steps, opens Google's
  settings, and a *Paste* button takes the copied address. A page of Google Calendar or its public address pasted by
  mistake is recognised and the pill says which address to take instead.
- Steam games: a panel with the covers of your installed games and the ones played lately. A click starts a game; one that
  is not installed any more opens in Steam. Open it with the *Games* button for the sidebar, or search for *Games*.

## 0.1.5

### New

- Sweep, after [eay-sweep](https://github.com/Eay-Core/eay-sweep). When the pill has nothing else to say it shows memory and disk
  C: as two small rings, where it used to say good evening next to the date. A click opens Sweep: the space on C: with how
  much of it is junk, memory in use, and the caches and build folders that tools make again (Windows Temp, browser caches,
  npm, pip and Cargo caches, `node_modules`, Rust `target/` and more), found in your user folder. Choose what can go and it
  moves to the Recycle Bin after one more click, so it can be restored. Windows, programs and folders with keys are never
  touched, and only names and sizes are read.
- Sweep looks for junk by itself 45 seconds after the laptop starts or wakes (later if a game is running), so the panel is
  ready when it opens. Otherwise only *Look again* and a clean-up start it. What it found last is kept, so after a
  restart the panel shows it at once while it looks again.
- A sidebar, like Samsung's edge panel: a small tab at the right edge of the screen opens a column of buttons for apps,
  folders, websites and things BarOK does (Sweep, screenshot, clipboard, home, settings, show desktop, Task Manager, lock).
  The + button adds one, a right click moves or removes it, and Settings → Sidebar switches it off and lists the buttons. The
  tab starts in the middle of the edge; drag it up or down to put it anywhere, and it stays there. Win+Alt+S opens it from the keyboard (Tab and the arrow keys move between its buttons); any
  other shortcut can be typed in Settings → Sidebar. It starts with Downloads, Github Random, GitHub, Sweep, screenshot and settings. Over something full
  screen the tab stays away.
- Two sticky notes above the calendar in the home panel, yellow and pink as on a corkboard. Write on them, and pin one to
  a day from its menu (today, the next days or the day chosen in the calendar): that day gets a line in the note's colour,
  and the note shows in its list. Then a clock face asks for the time: the hour on two rings (1–12 outside, 13–00 inside),
  then the minutes in fives; *No time* keeps the day alone. A note with a time is reminded like an event. Days with events get a line
  instead of dots. Settings → Home panel switches the notes off.
- Reminders: 30 minutes before an event (or 15, or an hour, or never, in Settings → Notifications) a card comes at the top
  right of the main screen, with *In 5 minutes* and *Dismiss*. It covers events from calendars, own events with a time and
  sticky notes pinned to a day whose text has a time, such as "meeting 14:00".
- The sidebar's tab can be dragged across the screen to the left edge, and back; Settings → Sidebar has the same choice.
- Google Calendar is one step away: the home panel offers to connect it, and Settings → Weather and accounts opens the
  page of Google Calendar where its secret iCal address is, to paste below.
- Settings are tidied: Sidebar comes right after Bar, the islands of AI limits and Sweep are switched only in their own
  pages, the home panel page says that the pill opens Sweep, and the sidebar's shortcut is in the list of all shortcuts.
- Settings → Sweep: the rings in the pill, a Sweep island for the bar, the folders to look in, and the Recycle Bin.

## 0.1.4

### New

- Music has an island of its own on the bar: the cover, the title and a key to play or pause. A click opens the music panel with
  the player, the songs that come next, and a button that opens your music player (Aeri unless you name another under `[music]`
  in `config.toml`). The list looks like Aeri's own: cover, title, artist and length of every song still to come, scrolling. A
  click plays a song now, the cross takes it out of the queue. The list comes from Aeri on this computer once *Stream Deck* is
  on in its settings; only the covers are fetched, from YouTube's picture servers. The home panel and the pill leave music to it.
- Wi-Fi, sound and battery have an island of their own on the left, which opens the quick settings. The clock island then shows only
  the date and the time.
- A power button at the end of the bar: lock, sleep, sign out, restart or shut down.
- Above the songs to come: like the song, repeat and shuffle, as in Aeri.
- Song titles from video sites lose "(Official Video)" and the like, and "Artist - Song" puts the artist where it belongs.
- The battery says how long it will last while it is not charging, and the pill warns at 20, 10 and 5 percent.
- The GitHub island of Epinnn14 sits next to the clock, and the bar steps aside for Roblox in full screen.
- The GitHub panel names the months and weekdays of its grid, says the date and count of each day when pointed at, and lists
  the last commits in the repositories of `C:\Belajar\Github Random` (read with git on this computer). A note says why commits
  to private repositories may not count on GitHub.
- The GitHub panel can show your whole account once GitHub's own command line is signed in (`gh auth login`): your picture
  and name, every contribution of the year including private ones, a fourth card for the year, the repositories pushed to
  last with their language, stars and a *Private* tag, your open pull requests and issues, and a bell with the number of
  unread notifications. BarOK only asks `gh`; it never sees your password or token. Until then the panel says how to connect.
- Today is outlined in the grid, and a legend under it shows what the shades mean.
- BarOK keeps its own log, `barok.log` in its folder, opened from Settings → About: starts, updates, crashes, game mode, the
  connection to Aeri and low battery. It never writes a title, a name or an address, and keeps at most two files of 512 KB.

### Changed

- Out of the box the bar is: quick settings, clock, GitHub, music, pill, apps and power. Processor, memory, disks and AI limits are still
  under Settings → Bar → Islands. A bar that was never rearranged moves to the new order by itself.
- The bar hides until the pointer touches the bottom of the screen or the Windows key opens Start, so windows get the whole screen.
  Settings that came from 0.6.0 are moved to this once; choose otherwise under Settings → Bar and it stays.
- `--install` also starts BarOK with Windows, so it is there from every sign-in until you uninstall it.
- After a restart the Windows taskbar no longer shows for a few seconds before BarOK: when Windows shuts down, the taskbar stays
  set to hide itself, and BarOK takes over from there. `--install` also takes away the few seconds Windows waits after signing in
  before it starts programs (this makes other startup programs come sooner too); `--uninstall` puts the wait back.

## 0.6.0

### New

- BarOK speaks 16 languages: English, Czech, German, Spanish, French, Italian, Hungarian, Polish, Portuguese, Vietnamese, Turkish,
  Russian, Japanese, Korean, and Chinese in both ways of writing. It follows the language of Windows, or the one you choose under
  Settings → General.
- "Dentist tomorrow 3pm" works in all of them, and so does a timer. BarOK also understands the languages of the keyboards you have
  installed.
- A button in the corner shows the desktop, and a second click brings your windows back. Turn on "Show desktop" under Settings → Bar →
  Islands. It can be dragged along the bar like the others.
- Win and Alt+Tab can open BarOK in full-screen games too. They follow what you chose under Settings → Shortcuts.
- Win+N opens the notifications, Win+Ctrl+V the volume of each app, and Ctrl+Esc opens Start.
- The clipboard list has a button that clears everything you did not keep, and buttons to copy, keep and delete on the chosen row.
- The limits of Claude can come from the Claude app, without Claude Code. Choose it under Settings → AI limits.
- A click on the cover or the title of a song opens its player.
- Alt+Tab shows a picture of minimized windows.
- Your own events count down in the pill, not only those from calendar links.
- The list of Wi-Fi networks has a button to look again.
- Every download comes with a checksum and a proof that it was built from the public code.

### Better

- The settings stay open next to other windows, so you can look something up while you change them.
- Login codes from notifications are not written to the disk, unless you keep one. Those that older versions kept there are removed.
- Notifications are read only while something shows them, and only when there are new ones.
- The bars of the player follow the music, also when it is quiet or plays on another output.
- Live wallpapers keep moving while a panel is open.
- Panels leave the disks and the power settings alone until something shows them, so they open faster.
- Search finds names with more accents without typing them, and knows more kinds of web addresses.
- Chinese, Japanese and Korean text is drawn inside the field while you compose it.
- Removing BarOK leaves nothing behind that it added elsewhere.
- The language no longer depends on your region. With Windows in English, BarOK is in English.

### Fixed

- The Start menu of Windows should no longer open together with ours. That happened with games like Counter-Strike 2, on a busy PC, and
  next to PowerToys. If it still does for you, tell us in which game.
- Start opens only when Win was pressed alone, not after a longer shortcut.
- The taskbar of Windows hides also when BarOK starts before it. A restart of Explorer is no longer held up, and icons in the background
  come back after it.
- With space reserved for the bar, windows end where it begins again.
- The bar stays while the menu of an icon in the background is open. Their menus open next to them, and a double click reaches them.
- Notifications of Windows make their sound again.
- BarOK joins WPA3 and older WPA networks, and keeps a saved network when joining fails.
- The brightness of a laptop screen is right on battery, and quick settings notice the charger and waking up.
- Previews of windows come back after the graphics driver was reset.
- A window closed in Alt+Tab no longer leaves a gap, and a last row that is not full stands in the middle.
- "Draw on it" opens the picture in newer versions of the Snipping Tool.
- Space on a button no longer types a space into the search field as well.
- Cleared notifications stay cleared.
- The pill names only programs that really use the microphone.
- The limits of Codex come from the newest session of the account you use.
- Events that repeat once a quarter, every two weeks or on extra dates show on the right days.
- Login codes that look like a year are found, and telephone numbers are not taken for one.
- The calculator reads 5,000 as five thousand, and a price is no longer taken for a time.
- A copy of more than 500 files is kept whole.
- "Run as administrator" keeps what a shortcut hands to its program.
- Steam games are in Start once, not twice.

More than fifty people made this version. For the languages, thank you @AlexBrin, @ltwpzhg3794-cmyk, @NikolaJyun, @giorno3247, @nazunamoe,
@networkchannel, @pavelsiller, @ardakrt, @aquirozdev, @DeadforKen, @miguepaintball, @VitorAf0nso, @luh3o, @recn1, @23xjzjdfqif123175,
@Carpethuret and @Taekominami! For everything else, thank you @4i8, @9050nasser, @AakashMutum, @adityasinha-4real, @akashsaladi,
@benoitzelsmann, @BlackSoul1337, @CJKaufman, @cremedebacuri, @Danielxpj, @daviddimi, @demacrook, @DizaDesire, @dxrk666, @fransobral,
@GOLDSTEALTH, @Hasher95, @Incognito391, @Istiak-ahamed, @lemon079, @lunar-me, @mirpri, @MMETehrani, @Normolo, @p4c1f1cu5, @pyrosensei,
@RevKM, @rudycelekli, @saltlake002, @ssh-gaurav, @uqruu8, @vijaydotin, @vladimirdeynichenko, @VoolFI71, @webtools-dotcom, @X1nDi, @Xiasts,
@yrCodem, @yuvrajsarvaiya505-lgtm, @damian5602, @melkor2193 and @brnmadalena, and everyone who wrote down what went wrong!

## 0.5.0

### New

- Icons of programs in the background can be pinned to the bar. Choose "Pin icons" in quick settings, or go to Settings → Bar → Tray
  icons.
- With a bar on every screen, each can show only the apps that have a window there. It is "Open apps" under Settings → Bar.
- Panels can float beside the bar, so nothing on it moves when they open. Turn on "Floating panels" under Settings → Bar.
- The preview of a player has buttons for previous, pause and next, and they reach that player and no other.
- The volume of each app is one click away: the arrow next to the volume in quick settings.
- The size of the app icons on the bar can be chosen, from 16 to 32 pixels.
- A middle click can close an app instead of opening a new window. There is a switch for it under Settings → Bar.
- The disk island can show how busy the disk is instead of the free space.
- The accent can be the one of Windows. That also follows programs with moving wallpapers when they set it.
- The brightness of a screen that shows HDR can be changed.

### Better

- Search finds files on all disks when Windows is set to index them.
- New programs show up in Start within seconds, and uninstalled ones leave it.
- A click on a notification opens what it is about when the program says where that is.
- The bar steps aside for more games, not only those from Steam.
- Another tab or another page of the settings changes only what is new, and the rest no longer blinks. Changing a colour or a size no
  longer takes you back to the top of the page.
- Icons in the notification area are sharp.
- A picture of the wallpaper stands in for the glass on Windows 10, and the icons there are no longer empty boxes. BarOK is still made
  for Windows 11.

### Fixed

- SourceTree and other programs that show their progress on the taskbar no longer crash at their start.
- Menus of icons in the background stay open, and the bar no longer covers their last entries.
- Pinned profiles of Chrome and Brave have their own icon, open, and keep their windows to themselves.
- The bar comes back over maximized windows that draw their own title bar.
- Programs that dim the screen or draw on it no longer make the bar go away.
- Alt+Tab goes to the previous window even when the pointer lies over another one.
- Turning off the bar on other screens no longer crashes BarOK when the settings are open on one of them.
- A laptop beside a bigger screen has its brightness back, and a screen that cannot be dimmed no longer dims another one.
- Events made in other time zones show at the right time. Events on weekdays stay away from the weekend, and those that give their length
  have one.
- "timer 1.5h" runs for an hour and a half, not for fifteen hours.
- A screenshot flies into the pill once, not twice.
- The preview of a colour stays in sight while you pick it.

Most of this was made by people who joined in since the last version. Thank you @yanexx01, @W4L0KI, @marotherwise, @ardakrt, @till-tus,
@AetherLapse, @usopp-sama, @VitorAf0nso, @desmonub, @juminai, @MihCWats, @samu-el, @Kukzze, @yrCodem, @uqruu8, @arex6240,
@Jnyananjan, @dlndaii, @n3vzery, @electr0x0 and everyone who wrote down what went wrong!

## 0.4.1

### Fixed

- Maximized windows end where the bar begins. The space for the bar was not kept before, so it covered their edge.
- Pinned programs like Steam and Proton VPN have their icon back, and open with a click.
- Icons of programs in the background stay in the list. Some of them, Proton VPN for one, were gone after a moment.
- Windows of programs that run as administrator come back when you click them on the bar.
- Pins keep the order they have on the Windows taskbar, also when some of the programs are open already.
- BarOK no longer closes right after its start on some versions of Windows when there are a few notifications.
- The bar no longer waits for the Windows taskbar to answer. That could make it hang, most of all on older versions of Windows 11.
- Events that repeat every month show all their dates, and "the second Tuesday" or "the last working day" are understood.

### Better

- Win+B goes to the icons of programs in the background. The arrow keys move between them, and Shift+F10 or the menu key opens their
  menu.

Most of this comes from people who found the cause or sent the fix. Thank you @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu and @MortezaFp!

## 0.4.0

### New

- Win+V opens what you copied: texts, links, colours, files, and pictures large enough to see. Type to search, and Enter puts it
  right where you were typing. What you need often can be kept for good.
- A screenshot flies into the pill and waits there for a few seconds. Drag it into a chat or a folder, or point at it for a closer
  look and draw on it. It goes away by itself and stays in the list. If you would rather not see it, there is a switch under
  *Settings → Notifications*.
- Everything in the list can be dragged out into any program.

### Better

- The bar no longer comes out over a game or a video in full screen when the pointer gets to the edge of the screen.

## 0.3.1

### Better

- A program started from Start, from search or from the bar has the keyboard at once. Before, you often had to click into it first,
  most of all with browsers.

## 0.3.0

### New

- The menu of an app in Start and in search opens the location of its file, and uninstalls it after a question. Apps from the Store
  also have a way to their settings there.
- The menu of an app on the bar opens the location of its file too.

### Better

- Menus over a panel are frosted, so that the text under them no longer shines through.

## 0.2.0

The first version to download, and the first that can replace itself with the next one.

### New

- BarOK looks for new versions. The pill says when there is one, a click shows what is new, and one more click brings it. If the
  new version does not start, the old one takes its place again.
- Windows can be moved by dragging their preview out of the bar, also to another screen.
- The agents of T3 Code can speak up in the pill when they need an answer. It is off until you switch it on under Notifications.
- Apps found by searching can be pinned to Start.

### Better

- Alt+Tab lays windows out wider than tall, so two or three of them are next to each other.
- A bar that hides comes back faster, and spreads out from where the pointer is.
- AI limits take less room: small rings on the bar, everything else after a click.
