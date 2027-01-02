# Changing BarOK

Start with [docs/DESIGN.md](docs/DESIGN.md); it is short and says which rules must hold.

BarOK is a personal copy of [Smooth](https://github.com/fursonek/smooth). Fixes from Smooth can be brought in with
`git remote add smooth https://github.com/fursonek/smooth.git`, `git fetch smooth` and `git merge smooth/main`; expect
conflicts where the name changed.

## Inside BarOK

Moved here from the README, which stays short for people who only want to use BarOK.

### What it costs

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

### Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light and casting have no public interface, so those tiles open the page Windows has for them.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, so the Windows key and
  Alt+Tab behave as usual there.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: touch screens, input method editors, games in exclusive full screen, ARM64.

### Limits from anywhere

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

### The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.

## Building

[Rust](https://rustup.rs) and the Visual Studio C++ build tools are all that is needed.

```
cargo build -p barok-shell --profile fast     builds in seconds, runs like the release
target\fast\barok.exe --try                   beside your taskbar, no keys taken
```

Please use `--try` while working. If you do hide the taskbar and something goes wrong, `barok --restore` brings it back.

## Before you send a change

```
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

- Logic belongs in `core`, with a test. A bug that can be tested gets a test that failed before the fix.
- A change to a view comes with a picture: `barok --render home out.png`, dark and light, and once with `de` or `ru`, whose texts are
  longer. It also says which texts did not fit.
- Nothing may run while nothing happens. After a change to timers or animations, look at the processor time of an idle copy.
- Anything near the taskbar must survive `taskkill /F` at any moment.
- `unsafe` stays in `platform`, `compose` and the few window files of `shell`, close to the call that needs it.
- Texts of the interface go through `tr("…")`. English is the key; the other languages are files in `crates/core/src/lang/`, one line each.
  A sentence with a value in it is one text with `{}`, never pieces put together, because the order of words differs.
- New dependencies need a reason. There are few on purpose.
- Sweep decides what is junk in `core::sweep` (with tests, after eay-sweep) and looks and cleans in `platform::sweep`. Every
  path is classified again just before it goes, nothing is deleted for good (only `SHFileOperationW` with `FOF_ALLOWUNDO`), and
  `off_limits` paths are not even entered.
- The GitHub panel asks `gh api graphql` (the query is `github::QUERY` in `core`) and `gh api notifications`, so the sign-in stays
  with `gh`. Without `gh`, or signed out, it falls back to the public contributions page. Never read or store a token in BarOK.
- Badges and download rings come from a stand-in for Explorer's list of tasks (`platform::tray`, after Smooth 0.7): our
  `Shell_TrayWnd` carries a `TaskbandHWND` pointing to it, so programs' `ITaskbarList3` calls (`SetOverlayIcon`,
  `SetProgressValue`) reach it, and it forwards every message to Explorer's real one. Explorer's own windows are never changed.
- `barok --settle <pid>` waits for that process to end and then runs: the welcome screen's *Install* copies the program,
  starts the installed copy with it and quits.
- `Config::SETUP` counts BarOK's own starting points. Each step changes an old file once (4: Start without all apps, 5: the
  simple mode off for a copy from before) and a new file starts at the latest.
- Steam games are read from `appmanifest_*.acf`, `localconfig.vdf` (`feeds::played`) and `appcache/librarycache` only; nothing
  asks Steam or the network.
- Code taken from Smooth 0.7 or the All-in-One Utility widgets keeps a line naming it at the top of the file; both are GPL-3.0.

## Languages

A better translation is a change to one line in one file, and very welcome. Another language is a copy of `lang/pl.txt` and its name in
`languages!` in `i18n.rs`; the list in the settings, the detection of the language of Windows and `--render` pick it up, and a test checks that the file has
everything the others have. At the top of a file:

- `@tags`: what Windows calls the language, such as `zh-TW|zh-HK`. Only needed when it is not the name of the file.
- `@plural`: how many forms a number has: `one`, `one-other`, `french`, `czech`, `polish` or `east-slavic`. The texts with `one|many` as the key need as many forms.
  The number goes in front, or where a form has `{}`.
- `@long_date`, `@month_year`, `@months` (as in a date), `@months_nominative` (on their own), `@days`, `@days_short`, `@units`.
- `@add_…`: words that are understood when somebody adds an appointment or starts a timer, with commas between them. `@add_short` are those names of days
  that are also ordinary words, `@add_joiners` the words in front of a day or a time ("on", "at"), `@add_at` those of them that only stand before a time.

Look at the result with `barok --render settings-general out.png de`, and at narrow places such as `quick`, `home`, `settings-bar` and `settings-ai`.
The command names the texts that were cut.

## Making a release

1. Write a section `## x.y.z` at the top of [CHANGELOG.md](CHANGELOG.md). It is the text of the release and what people read before they update.
   Use headings, lists and plain sentences; the program shows nothing else.
2. Set the same version in `Cargo.toml`, and run `cargo check` so that `Cargo.lock` follows.
3. Commit, then `git tag vx.y.z` and `git push origin main vx.y.z`.

[The workflow](.github/workflows/release.yml) compares the three, tests, builds and publishes. Copies of BarOK look for it a few times a day (*Look for new versions* under Settings → About, on at
first) and offer it in the pill, so try the build before the tag. To take a release back, delete it on GitHub and publish a higher number: nobody goes back to a lower one.

### winget and SmartScreen

- **winget**, the first time by hand: with the release published, run
  `wingetcreate new https://github.com/Epinnn14/BarOK/releases/download/vX.Y.Z/barok.exe` (from
  [winget-create](https://github.com/microsoft/winget-create)), answer `Epinnn14.BarOK` as the identifier, portable as the type,
  and let it open the pull request to microsoft/winget-pkgs. Once merged, `winget install Epinnn14.BarOK` works, and with a
  `WINGET_TOKEN` secret in the repository the `winget` job of the release workflow sends every later version by itself.
- **SmartScreen** warns about a program that is not signed and not yet known. [SignPath Foundation](https://signpath.org) signs
  open-source projects for free once the repository is public and accepted; until then the warning stays, and
  *More info → Run anyway* gets past it.

## Reporting a problem

Say which build of Windows you have (`winver`), how many screens and at what scaling, and whether it also happens with `--try`. If BarOK ended by itself,
add `%LOCALAPPDATA%\BarOK\crash.txt`.

## Licence

Contributions to `motion`, `shapes` and `compose` are under MIT or Apache-2.0, at the choice of whoever uses them; everything else is under GPL-3.0.
