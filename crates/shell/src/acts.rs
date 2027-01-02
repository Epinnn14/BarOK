//! Doing what was asked for.
use crate::app::{App, Tick};
use crate::jobs;
use crate::overlay::{grows_from, panel_owner, Slot};
use crate::state::*;
use crate::surface::{Poke, STEP};
use crate::views::topic;
use barok_core::edit::TextBox;
use barok_core::i18n::tr;
use barok_core::removal::Remove;
use barok_core::stash::StashKind;
use barok_core::store::{OwnEvent, Todo};
use barok_core::{quickadd, Rect};
use barok_platform::{apps, audio, clipboard, media, net, notify, power, taskbar, tray, util, wallpaper, wins};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::RECT;

/// Where an action was started.
#[derive(Clone, Copy)]
pub struct At {
    pub monitor: isize,
    pub slot: Slot,
    pub from: Rect,
    pub x: f32,
    pub y: f32,
}

impl App {
    pub fn show_desktop(&mut self) {
        self.close(false);
        if !taskbar::toggle_desktop() {
            self.say(tr("Show desktop"), tr("That did not work"));
        }
    }
    pub fn act(&mut self, a: Act, at: At) {
        // A menu is gone once something was chosen from it; the clock face turns from hours to minutes in place.
        if at.slot == Slot::Menu && !matches!(a, Act::Clock(..)) {
            self.close_menu();
        }
        match a {
            Act::None | Act::Slide(_) => {}
            Act::Open(What::Menu(m)) => {
                // A menu of the bar has nothing to do with the panel that is open next to it.
                if matches!(at.slot, Slot::Bar(i) if self.panel().is_some_and(|p| grows_from(&self.st, p) != Some(i))) {
                    self.close(false);
                }
                self.open_menu(What::Menu(m), at.monitor, at.x, at.y)
            }
            // It must not take the keyboard from whatever the screenshot is for.
            Act::Open(What::Shot) => self.open_soft(What::Shot, at.monitor, at.from),
            Act::Open(w) => {
                let from = matches!(w, What::Windows(_)).then_some(at.from);
                self.open(w, Some(at.monitor), from)
            }
            Act::Toggle(w) => {
                if self.is_open(&w, at.monitor) && !self.soft {
                    self.close(true)
                } else {
                    let from = (self.st.cfg.bar.floating_panels && panel_owner(&self.st, &w).is_some() || matches!(w, What::Widget(barok_core::config::Island::Apps))).then_some(at.from);
                    self.open(w, Some(at.monitor), from)
                }
            }
            Act::Close => self.close(true),

            Act::App(id) => self.app(&id, at.monitor),
            Act::Windows(id) => self.open(What::Windows(id), Some(at.monitor), Some(at.from)),
            Act::Launch(id) => self.launch(id, false),
            Act::Jump(index, id) => jobs::aeri_say(barok_core::aeri::jump(index, &id)),
            Act::Unqueue(index, id) => jobs::aeri_say(barok_core::aeri::remove(index, &id)),
            Act::Aeri(ask) => {
                // The button changes at once; Aeri's next message says how it really is.
                if let Queue::Live(l) = &mut self.st.queue {
                    l.expect(ask);
                    self.dirty |= topic::QUEUE;
                }
                jobs::aeri_say(ask.json());
            }
            Act::Admin(id) => self.launch(id, true),
            Act::NewWindow(id) => self.launch(id, false),
            Act::Pin(id) => {
                let mut v = self.st.pins().to_vec();
                if !v.contains(&id) {
                    v.push(id);
                }
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::Unpin(id) => {
                let mut v = self.st.pins().to_vec();
                v.retain(|p| *p != id);
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::StartPin(id, on) => {
                let mut v = crate::views::start::pinned(&self.st);
                v.retain(|p| *p != id);
                if on {
                    v.push(id);
                }
                self.set(|c| c.bar.start_pins = Some(v));
            }
            Act::Uninstall(id) => {
                self.expect();
                self.close(false);
                if let Some(a) = self.st.app(&id).cloned() {
                    if matches!(a.remove, Remove::Package(_)) {
                        self.say(&tr("Uninstalling {}").replace("{}", &a.name), "");
                    }
                    jobs::uninstall(&self.link, a);
                }
            }
            Act::HideApp(id) => self.set(|c| c.bar.hidden_apps.push(id)),
            Act::ChooseIcon(id) => {
                self.close(false);
                jobs::choose_icon(&self.link, id);
            }
            Act::ResetIcon(id) => self.set(|c| {
                c.bar.icons.remove(&id);
            }),
            Act::CloseApp(id) => {
                for h in self.windows_of(&id, at.monitor) {
                    wins::close(h);
                }
            }
            Act::EndTask(id) => {
                let mut pids: Vec<u32> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd) == Some(&id)).map(|w| w.pid).collect();
                pids.sort_unstable();
                pids.dedup();
                let failed = pids.into_iter().filter(|p| !wins::end_task(*p)).count();
                if failed > 0 {
                    self.say(tr("Windows did not allow it"), &self.st.app_name(&id));
                }
            }
            Act::EndProcess(pid) => {
                if !wins::end_task(pid) {
                    self.say(tr("Windows did not allow it"), "");
                }
            }
            Act::Window(h) => {
                self.close(false);
                wins::activate(h);
            }
            Act::ShowDesktop => self.show_desktop(),
            Act::CloseWindow(h) => self.close_windows(vec![h]),
            Act::CloseAll(id) => {
                let all = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd) == Some(&id)).map(|w| w.hwnd).collect();
                self.close_windows(all);
            }

            Act::Media(c) => {
                if c == media::Cmd::Toggle {
                    // Do not wait for the player to answer.
                    if let Some(t) = &mut self.st.track {
                        (t.position, t.at, t.playing) = (t.now(), Instant::now(), !t.playing);
                        self.dirty |= topic::MEDIA;
                    }
                }
                let _ = self.to.media.send(c);
            }
            Act::Timer(s) => self.timer(s, false),
            Act::Focus => self.timer(self.st.cfg.home.focus_minutes * 60, true),
            Act::TimerPause => {
                if let Some(t) = &mut self.st.timer {
                    match t.paused.take() {
                        Some(left) => t.ends = Instant::now() + left,
                        None => t.paused = Some(t.left()),
                    }
                }
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }
            Act::TimerStop => {
                self.st.timer = None;
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }

            Act::Tab(t) => {
                self.set_field(None);
                self.st.tab = t;
                self.dirty |= topic::VIEW;
            }
            Act::Paste(id) => self.paste(id),
            Act::StashCopy(id) => self.copy_item(id),
            Act::Sort(s) => self.sort_clips(s),
            Act::Edit(p) => self.draw_on(p),
            Act::StashPin(id) => {
                if let Some(i) = self.st.stash.items.iter_mut().find(|i| i.id == id) {
                    i.pinned ^= true;
                }
                self.forget_pictures(vec![]);
            }
            Act::StashDelete(id) => {
                let gone = self.st.stash.remove(id);
                self.forget_pictures(gone);
            }
            Act::CalendarPaste => match clipboard::read(self.link_host()) {
                Some(clipboard::Clip::Text(t)) => {
                    self.add_calendar(&t);
                }
                _ => self.say(tr("No calendar address here"), tr("Copy “Secret address in iCal format” in Google Calendar first")),
            },
            Act::StashClear => {
                let gone = self.st.stash.clear();
                self.forget_pictures(gone);
            }
            Act::TodoDone(i) => {
                if let Some(t) = self.st.todos.get_mut(i) {
                    t.done ^= true;
                }
                self.todos_changed();
            }
            Act::TodoDelete(i) => {
                if i < self.st.todos.len() {
                    self.st.todos.remove(i);
                }
                self.todos_changed();
            }
            Act::Agent(id) => {
                if self.st.toast.as_ref().is_some_and(|t| t.to == To::Thread(id.clone())) {
                    self.st.toast = None;
                    self.dirty |= topic::NOTES;
                }
                if let Some(link) = barok_platform::agents::root().and_then(|r| barok_platform::agents::link(&r, &id)) {
                    self.act(Act::Url(link), at);
                }
            }
            Act::NoteOpen(id) => {
                let note = self.st.notes.iter().find(|n| n.id == id).or(self.st.toast.as_ref().map(|t| &t.note)).cloned();
                self.dismiss(id);
                match note {
                    Some(notify::Note { link: Some(l), .. }) => self.act(Act::Url(l), at),
                    Some(n) if !n.aumid.is_empty() => self.show(&self.st.sender(&n)),
                    _ => {}
                }
            }
            Act::NoteDismiss(id) => self.dismiss(id),
            Act::NotesClear => {
                self.to.notes(notify::Cmd::Clear);
                self.st.notes.clear();
                self.st.toast = None;
                self.dirty |= topic::NOTES;
            }
            Act::CopyCode => {
                if let Some(c) = self.st.code.clone() {
                    if self.copy(&c.digits) {
                        self.st.code = Some(Code { copied: true, until: Instant::now() + Duration::from_millis(1800), ..c });
                        self.dirty |= topic::PILL;
                    }
                }
            }

            Act::Day(d) => {
                self.st.day = d;
                self.dirty |= topic::VIEW;
            }
            Act::Month => {
                self.st.month ^= true;
                self.dirty |= topic::VIEW;
            }
            Act::EventDelete(i) => {
                if i < self.st.own.len() {
                    self.st.own.remove(i);
                }
                self.events_changed();
            }
            Act::Field(f) => self.set_field(Some(f)),
            Act::Submit(f) => self.submit(f),
            Act::Result(i) => {
                if let Some(h) = self.st.results.get(i).cloned() {
                    self.act(h.act, at);
                }
            }

            Act::Session(s) => {
                barok_platform::log!("{s:?} asked for");
                self.close(false);
                self.save();
                match s {
                    Session::Lock => util::session::lock(),
                    Session::Sleep => util::session::sleep(),
                    Session::SignOut => util::session::sign_out(),
                    Session::Restart => util::session::restart(),
                    Session::ShutDown => util::session::shut_down(),
                }
            }

            Act::Wifi(on) => {
                self.st.net.wifi = Some(on);
                let _ = self.to.net.send(net::Cmd::WifiPower(on));
                if on {
                    self.after(Tick::Rescan, 0);
                }
                self.dirty |= topic::NET;
            }
            Act::RefreshWifi => self.after(Tick::Rescan, 0),
            Act::Bluetooth(on) => {
                self.st.net.bluetooth = Some(on);
                let _ = self.to.net.send(net::Cmd::BluetoothPower(on));
                self.dirty |= topic::NET;
            }
            Act::Connect(ssid, ask) => {
                if ask {
                    self.st.drafts.insert(Field::WifiPassword, TextBox::default());
                    self.st.wifi_ask = Some(ssid);
                    self.set_field(Some(Field::WifiPassword));
                    self.dirty |= topic::VIEW;
                } else {
                    self.st.wifi_ask = None;
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, None));
                }
            }
            Act::Disconnect => {
                let _ = self.to.net.send(net::Cmd::Disconnect);
            }
            Act::Output(id) => {
                self.st.sound.device.clone_from(&id);
                let _ = self.to.audio.send(audio::Cmd::Device(id));
                self.dirty |= topic::SOUND;
            }
            Act::Mixer => {
                self.st.mixer ^= true;
                let _ = self.to.audio.send(audio::Cmd::Watch(self.st.mixer));
                self.dirty |= topic::SOUND;
            }
            Act::Mute => {
                self.st.sound.muted ^= true;
                let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                self.dirty |= topic::SOUND;
            }
            Act::MuteApp(exe, on) => {
                for s in self.st.sound.sessions.iter_mut().filter(|s| s.exe == exe) {
                    s.muted = on;
                }
                let _ = self.to.audio.send(audio::Cmd::SessionMute(exe, on));
                self.dirty |= topic::SOUND;
            }
            Act::Mode(m) => {
                self.st.mode = Some(m);
                let _ = self.to.power.send(power::Pick::Mode(m));
                self.dirty |= topic::POWER;
            }
            Act::Plan(id) => {
                self.st.plans.iter_mut().for_each(|p| p.active = p.id == id);
                let _ = self.to.power.send(power::Pick::Plan(id));
                self.dirty |= topic::POWER;
            }

            Act::Tray(i) => {
                let again = self.tray_click.take().is_some_and(|(k, t)| k == i && t.elapsed() < tray::double_click_time());
                if !again {
                    self.tray_click = Some((i, Instant::now()));
                    self.later(Tick::TrayClick, tray::double_click_time().as_millis() as u64);
                }
                self.tray_icon(i, at, if again { tray::Click::Double } else { tray::Click::Left });
            }
            Act::TrayMenu(i) => self.tray_icon(i, at, tray::Click::Right),

            Act::Wallpaper(p) => util::thread("set wallpaper", move || {
                wallpaper::set(&p);
            }),
            Act::Install => jobs::install(&self.link),
            Act::Theme(i) => {
                let before = barok_core::share::code(&self.st.cfg);
                self.set(|c| barok_core::themes::PRESETS[i].apply(c));
                self.st.look_undo.get_or_insert(before);
            }
            Act::BarStyle(i) => {
                let before = barok_core::share::code(&self.st.cfg);
                self.set(|c| barok_core::themes::BAR_STYLES[i].apply(c));
                self.st.look_undo.get_or_insert(before);
            }
            Act::LookUndo => {
                if let Some(code) = self.st.look_undo.take() {
                    self.set(|c| {
                        let _ = barok_core::share::apply(c, &code);
                    });
                }
            }
            Act::LookCopy => {
                let code = barok_core::share::code(&self.st.cfg);
                if self.copy(&code) {
                    self.say(tr("Your look is copied"), tr("Send it to somebody; they paste it in the same place"));
                }
            }
            Act::LookPaste => {
                let text = match clipboard::read(self.link_host()) {
                    Some(clipboard::Clip::Text(t)) => t,
                    _ => String::new(),
                };
                let mut ok = false;
                self.set(|c| ok = barok_core::share::apply(c, &text));
                if ok {
                    self.say(tr("The look is on"), "");
                } else {
                    self.say(tr("No look here"), tr("Copy a line that starts with barok-look first"));
                }
            }
            Act::SettingsExport => {
                self.unsaved.config = true;
                self.save();
                let to = std::path::PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join(r"Documents\BarOK settings.toml");
                match std::fs::copy(crate::app::file("config.toml"), &to) {
                    Ok(_) => {
                        self.say(tr("Settings saved in Documents"), "BarOK settings.toml");
                        let p = to.to_string_lossy().into_owned();
                        util::thread("open", move || util::reveal(&p));
                    }
                    Err(e) => self.say(tr("Could not save the settings"), &e.to_string()),
                }
            }
            Act::SettingsImport => jobs::choose_settings(&self.link),
            Act::EditBar(on) => {
                self.st.editing = on;
                if on {
                    self.close(false);
                }
                self.dirty |= topic::ALL;
                self.aside();
            }
            Act::WallpaperPick => jobs::choose_wallpaper(&self.link),
            Act::WallpaperFolder => jobs::choose_wallpaper_folder(&self.link),
            Act::Shortcut(s) => {
                use barok_core::shortcuts::Kind as Of;
                let act = match s.kind {
                    Of::App => Act::App(s.target),
                    Of::Folder => Act::Url(crate::views::side::place(&s.target)),
                    Of::Web if s.target.starts_with("https://") => Act::Url(s.target),
                    Of::Web => Act::None,
                    Of::Action => match s.target.as_str() {
                        "sweep" => Act::Open(What::Widget(barok_core::config::Island::Sweep)),
                        "screenshot" => Act::Url("ms-screenclip:".into()),
                        "clipboard" => Act::Open(What::Clips),
                        "home" => Act::Open(What::Home),
                        "settings" => Act::Open(What::Settings(Page::General)),
                        "desktop" => Act::ShowDesktop,
                        "taskmgr" => Act::Url("taskmgr.exe".into()),
                        "lock" => Act::Session(Session::Lock),
                        "mic" => Act::Mic,
                        "games" => Act::Open(What::Games),
                        _ => Act::None,
                    },
                };
                // The sidebar has done its part.
                if matches!(act, Act::App(_)) {
                    self.close(false);
                }
                self.act(act, at);
            }
            Act::Clock(i, day, hour) => {
                if hour.is_none() {
                    if let Some(s) = self.st.stickies.get_mut(i) {
                        s.day = Some(day);
                        self.unsaved.stickies = true;
                        self.after(Tick::Save, 400);
                    }
                    self.st.day = day;
                }
                match self.shown.menu.as_mut() {
                    Some(m) => m.what = What::Menu(Menu::Clock(i, day, hour)),
                    None => self.open_menu(What::Menu(Menu::Clock(i, day, hour)), at.monitor, at.x, at.y),
                }
                self.dirty |= topic::AGENDA | topic::VIEW;
            }
            Act::ClockSet(i, day, minutes) => {
                if let Some(s) = self.st.stickies.get_mut(i) {
                    (s.day, s.minutes) = (Some(day), minutes);
                    self.unsaved.stickies = true;
                    self.after(Tick::Save, 400);
                }
                self.st.day = day;
                self.dirty |= topic::AGENDA | topic::VIEW;
            }
            Act::StickyDay(i, day) => {
                if let Some(s) = self.st.stickies.get_mut(i) {
                    s.day = day;
                    if day.is_none() {
                        s.minutes = None;
                    }
                    self.unsaved.stickies = true;
                    self.after(Tick::Save, 400);
                    if let Some(d) = day {
                        self.st.day = d;
                    }
                    self.dirty |= topic::AGENDA | topic::VIEW;
                }
            }
            Act::Remind(later) => {
                if let Some(s) = self.st.reminder.take() {
                    if later {
                        self.st.snoozed.push((s, self.st.now + 5 * 60));
                    }
                    self.dirty |= topic::VIEW;
                }
            }
            Act::StickyPin(i) => {
                let day = self.st.day;
                if let Some(s) = self.st.stickies.get_mut(i) {
                    s.day = if s.day == Some(day) { None } else { Some(day) };
                    if s.day.is_none() {
                        s.minutes = None;
                    }
                    self.unsaved.stickies = true;
                    self.after(Tick::Save, 400);
                    self.dirty |= topic::AGENDA | topic::VIEW;
                }
            }
            Act::SideAdd(s) => self.side_add(s),
            Act::SideRemove(k) => {
                self.set(move |c| {
                    if k < c.side.items.len() {
                        c.side.items.remove(k);
                    }
                });
                self.dirty |= topic::VIEW;
            }
            Act::SideMove(k, by) => {
                self.set(move |c| barok_core::shortcuts::shift(&mut c.side.items, k, by));
                self.dirty |= topic::VIEW;
            }
            Act::SideTab(t) => {
                self.st.side_tab = t;
                if self.panel() != Some(&What::Side) {
                    self.open(What::Side, Some(at.monitor), None);
                }
                self.dirty |= topic::VIEW | topic::EDIT;
            }
            Act::SideFolder => jobs::choose_folder(&self.link),
            Act::SweepScan => self.sweep_scan(),
            Act::SweepChoose(k) => {
                let s = &mut self.st.sweep;
                if !s.chosen.remove(&k) {
                    s.chosen.insert(k);
                }
                s.asking = false;
                self.dirty |= topic::SWEEP;
            }
            Act::SweepEvery(on) => {
                let s = &mut self.st.sweep;
                s.chosen = if on { s.groups.iter().map(|g| g.kind).collect() } else { Default::default() };
                s.asking = false;
                self.dirty |= topic::SWEEP;
            }
            Act::SweepOpen(k) => {
                let s = &mut self.st.sweep;
                s.open = if s.open == Some(k) { None } else { Some(k) };
                self.dirty |= topic::SWEEP | topic::VIEW;
            }
            Act::SweepClean => {
                let s = &mut self.st.sweep;
                if s.cleaning || s.scanning || s.picked().0 == 0 {
                    return;
                }
                if !s.asking {
                    s.asking = true;
                } else {
                    s.asking = false;
                    s.cleaning = true;
                    let folders = s.groups.iter().filter(|g| s.chosen.contains(&g.kind)).flat_map(|g| g.folders.iter().map(|f| (g.kind, f.0.clone()))).collect();
                    jobs::sweep_clean(&self.link, folders);
                }
                self.dirty |= topic::SWEEP | topic::VIEW;
            }
            Act::SweepCancel => {
                self.st.sweep.asking = false;
                self.dirty |= topic::SWEEP | topic::VIEW;
            }
            Act::GithubRepos(on) => {
                self.st.github_repos = on;
                self.dirty |= topic::VIEW | topic::GITHUB;
            }
            Act::ScreenDay(d) => {
                self.st.screen_day = d.clamp(-59, 0);
                self.dirty |= topic::VIEW | topic::SCREEN;
            }
            Act::Url(u) => {
                self.expect();
                self.close(false);
                let shot = u.starts_with("ms-screenclip:");
                util::thread("open", move || {
                    if shot {
                        // Our own panel should not be in the picture.
                        std::thread::sleep(Duration::from_millis(350));
                    }
                    util::open(&u);
                });
            }
            Act::Reveal(p) => {
                self.expect();
                self.close(false);
                util::thread("open", move || util::reveal(&p));
            }
            Act::Copy(t) => {
                if self.copy(&t) {
                    self.close(true);
                    self.say(tr("Copied"), &t);
                }
            }
            Act::Town(t) => {
                self.st.drafts.insert(Field::Town, TextBox::default());
                self.set_field(None);
                self.set(|c| c.weather.town = Some(t));
            }
            Act::Set(f) => self.set(|c| f(c)),
            Act::Autostart(on) => {
                if let Err(e) = crate::install::set_autostart(on) {
                    self.say(tr("That did not work"), &e.message());
                }
                self.st.autostart = crate::install::autostart();
                self.dirty |= topic::VIEW;
            }
            Act::Claude(to) => {
                let done = if to == Claude::Code { crate::install::claude_setup() } else { crate::install::claude_undo() };
                match &done {
                    Ok(()) if to == Claude::Code => self.say("Claude Code", tr("Connected. The limits appear after its next answer.")),
                    Ok(()) => {}
                    Err(e) => self.say(tr("That did not work"), e),
                }
                if done.is_ok() || to == Claude::Off {
                    self.set(|c| c.ai.claude = to != Claude::Off);
                }
                self.after(Tick::Limits, 0);
                self.st.claude_ready = crate::install::claude_ready();
                self.dirty |= topic::VIEW | topic::LIMITS;
            }
            Act::LookForUpdate => self.look_for_update(),
            Act::Update => {
                if let (Some(r), false) = (self.st.update.newer().cloned(), self.st.update.busy()) {
                    self.st.update.stage = Stage::Fetching(0.0);
                    self.dirty |= topic::UPDATE;
                    crate::update::fetch(&self.link, r, self.run.trial);
                }
            }
            Act::Mic => crate::jobs::mic(&self.link, Some(self.st.mic != Some(true))),
            Act::Input(id) => {
                // At once, not when Windows has answered.
                self.st.mic_input = id.clone();
                self.dirty |= topic::PRIVACY;
                crate::jobs::mic_input(&self.link, id);
            }
            Act::ColorPicker => {
                self.close(false);
                crate::pick::colour(&self.link);
            }
            Act::Quit => self.quit(),
            Act::RestartExplorer => util::thread("explorer", || {
                let mut pids: Vec<u32> = taskbar::explorer_bars().into_iter().map(wins::pid).collect();
                pids.dedup();
                for p in pids {
                    wins::end(p);
                }
                // Windows usually starts it again by itself.
                std::thread::sleep(Duration::from_secs(3));
                if taskbar::explorer_bars().is_empty() {
                    util::run("explorer.exe", "", false);
                }
            }),
        }
    }

    /// Close windows, and take them out of the lists at once rather than when they are gone.
    pub fn close_windows(&mut self, all: Vec<isize>) {
        for h in &all {
            wins::close(*h);
        }
        self.st.wins.retain(|x| !all.contains(&x.hwnd));
        self.st.switch.retain(|x| !all.contains(x));
        self.switch_all.retain(|x| !all.contains(x));
        self.st.selected = self.st.selected.min(self.st.switch.len().saturating_sub(1));
        self.dirty |= topic::ALL;
        self.after(Tick::Windows, 200);
    }
    fn windows_of(&self, id: &str, monitor: isize) -> Vec<isize> {
        self.st.windows_on(id, monitor).iter().map(|w| w.hwnd).collect()
    }
    /// A click on an app: start it, bring it forward, put it away, or go to its next window.
    fn app(&mut self, id: &str, monitor: isize) {
        let w = self.windows_of(id, monitor);
        let front = w.iter().position(|h| *h == self.st.active);
        let away = front.is_some_and(|i| self.st.wins.iter().any(|x| x.hwnd == w[i] && x.minimized));
        let Some(first) = w.first().copied() else {
            return self.launch(id.to_string(), false);
        };
        match front.filter(|_| !away) {
            Some(i) if w.len() == 1 => {
                self.close(false);
                self.poke(id, Poke::Dip);
                wins::minimize(w[i]);
            }
            Some(_) => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                // The one at the very back comes next, so clicking again goes through all of them.
                wins::activate(*w.last().unwrap());
            }
            None => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                wins::activate(first);
            }
        }
    }
    /// A click on something an app said: bring it forward. Unlike a click on its icon, this never puts it away.
    fn show(&mut self, id: &str) {
        // On whatever screen it is.
        let all: Vec<isize> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd).is_some_and(|o| o == id)).map(|w| w.hwnd).collect();
        let Some(w) = barok_core::tasks::to_show(&all, self.st.active) else {
            return self.launch(id.to_string(), false);
        };
        self.close(false);
        self.poke(id, Poke::Hop(STEP));
        wins::activate(w);
    }
    fn launch(&mut self, id: String, admin: bool) {
        self.expect();
        self.close(false);
        self.starts(&id);
        util::thread("launch", move || {
            apps::launch(&id, admin);
        });
    }
    fn timer(&mut self, secs: i64, focus: bool) {
        self.st.timer = Some(Timer { total: secs, ends: Instant::now() + Duration::from_secs(secs.max(1) as u64), paused: None, focus });
        self.cancel(Tick::Second);
        self.dirty |= topic::TIMER;
        if self.panel() == Some(&What::Start) {
            self.close(true);
        }
    }
    fn dismiss(&mut self, id: u32) {
        if id != 0 {
            self.to.notes(notify::Cmd::Remove(id));
            self.st.notes.retain(|n| n.id != id);
        }
        if self.st.toast.as_ref().is_some_and(|t| t.note.id == id) {
            self.st.toast = None;
        }
        self.dirty |= topic::NOTES;
    }
    fn tray_icon(&mut self, i: usize, at: At, c: tray::Click) {
        // Keyboard users can have their pointer on an entirely different monitor.
        if let (Some(t), Some(screen)) = (self.st.tray.get(i).cloned(), self.screen(at.monitor)) {
            let point = |x: f32, y: f32| (screen.m.x + (x * screen.scale).round() as i32, screen.m.y + (y * screen.scale).round() as i32);
            let (x, y) = point(at.x, at.y);
            let ((left, top), (right, bottom)) = (point(at.from.x, at.from.y), point(at.from.right(), at.from.bottom()));
            // Some programs open their menu with the left button too.
            if c == tray::Click::Right || self.shown.panel.is_none() {
                self.begin_tray_menu(screen.input, t.hwnd, tray::owner_pid(&t));
            }
            tray::click(&t, c, x, y, RECT { left, top, right, bottom });
        }
    }
    pub fn copy(&self, t: &str) -> bool {
        // Automatic checks leave the user's clipboard alone.
        if self.run.hands_off {
            return true;
        }
        clipboard::write(self.link_host(), &clipboard::Clip::Text(t.into()))
    }
    fn todos_changed(&mut self) {
        self.unsaved.todos = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::LISTS;
    }
    fn events_changed(&mut self) {
        self.unsaved.own = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::AGENDA;
    }

    /// Enter in a field, or the button next to it.
    /// Adds a pasted calendar address, or says what is wrong with it.
    pub fn add_calendar(&mut self, text: &str) -> bool {
        use barok_core::feeds::Calendar;
        let url = match barok_core::feeds::calendar(text) {
            Calendar::Feed(u) => u,
            Calendar::Public(u) => {
                self.say(tr("This is the public address"), tr("It only works if the calendar is shared with everybody. The secret address is a little further down"));
                u
            }
            Calendar::Plain => {
                self.say(tr("Only addresses that start with https:// work"), "");
                return false;
            }
            Calendar::GooglePage => {
                self.say(tr("That is a page of Google Calendar"), tr("Copy “Secret address in iCal format” under Integrate calendar instead"));
                return false;
            }
            Calendar::Nothing => {
                self.say(tr("No calendar address here"), tr("Copy “Secret address in iCal format” in Google Calendar first"));
                return false;
            }
        };
        if self.st.cfg.feeds.calendars.contains(&url) {
            self.say(tr("This calendar is already there"), "");
            return true;
        }
        let google = url.contains("calendar.google.com");
        let public = url.contains("/public/");
        self.set(|c| c.feeds.calendars.push(url));
        if !public {
            self.say(if google { tr("Google Calendar is connected") } else { tr("Calendar added") }, tr("Its events show in the home panel in a moment"));
        }
        true
    }
    pub fn submit(&mut self, f: Field) {
        let text = self.st.draft(f).trim().to_string();
        let clear = |a: &mut App| {
            a.st.drafts.insert(f, TextBox::default());
            a.dirty |= topic::EDIT;
        };
        match f {
            Field::Search | Field::Filter | Field::Clips | Field::SettingsFind => {}
            Field::Todo | Field::Agenda => {
                let today = self.st.today();
                // On another day's page a day has to be named only to mean a different one.
                let page = if f == Field::Agenda { self.st.day } else { today };
                let Some(e) = quickadd::parse(&text, today, page) else { return };
                let day = e.day;
                match (f, e.minutes) {
                    (Field::Todo, None) => {
                        self.st.todos.push(Todo { text: e.title, done: false, day });
                        self.todos_changed();
                    }
                    (_, m) => {
                        self.st.own.push(OwnEvent { title: e.title, start: day.at(m.unwrap_or(0)) });
                        self.events_changed();
                        if f == Field::Todo {
                            self.st.day = day;
                        }
                    }
                }
                clear(self);
            }
            Field::Timer => {
                if let Some(s) = quickadd::duration(&text) {
                    clear(self);
                    self.set_field(None);
                    self.timer(s, false);
                }
            }
            Field::WifiPassword => {
                if let Some(ssid) = self.st.wifi_ask.take() {
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, Some(self.st.draft(f).to_string())));
                }
                clear(self);
                self.set_field(None);
                self.dirty |= topic::VIEW;
            }
            Field::Town => {
                if let Some(t) = self.st.towns.first().cloned() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| c.weather.town = Some(t));
                }
            }
            Field::Calendar => {
                if self.add_calendar(&text) {
                    clear(self);
                    self.set_field(None);
                }
            }
            Field::Limits => {
                // Explorer copies paths in quotes.
                let from = text.trim().trim_matches('"').to_string();
                if from.starts_with("http://") {
                    self.say(tr("Only addresses that start with https:// work"), "");
                } else if from.starts_with("https://") || std::path::Path::new(&from).is_file() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.ai.sources.contains(&from) {
                            c.ai.sources.push(from)
                        }
                    });
                } else if !from.is_empty() {
                    self.say(tr("There is no such file"), &from);
                }
            }
            Field::SideApp => {
                let q = text.to_lowercase();
                let first = self.st.apps.iter().filter(|x| x.name.to_lowercase().contains(&q)).min_by_key(|x| (!x.name.to_lowercase().starts_with(&q), x.name.to_lowercase())).map(|x| x.id.clone());
                if let Some(id) = first.filter(|_| !q.is_empty()) {
                    clear(self);
                    self.side_add(barok_core::shortcuts::Shortcut::new(barok_core::shortcuts::Kind::App, id, ""));
                }
            }
            Field::SideKey => {
                let chord = barok_core::shortcuts::Chord::parse(&text);
                match chord {
                    Some(c) => {
                        clear(self);
                        self.set_field(None);
                        self.set(move |cfg| cfg.side.key = c.name());
                    }
                    None if text.is_empty() => {
                        self.set_field(None);
                        self.set(|cfg| cfg.side.key.clear());
                    }
                    None => self.say(tr("That is not a shortcut"), tr("Like Win+Alt+S: Win, Ctrl or Alt, and a letter, digit or F-key")),
                }
            }
            Field::SideWeb => match barok_core::shortcuts::web_address(&text) {
                Some(url) => {
                    clear(self);
                    let name = barok_core::shortcuts::web_name(&url);
                    self.side_add(barok_core::shortcuts::Shortcut::new(barok_core::shortcuts::Kind::Web, url, name));
                }
                None if !text.is_empty() => self.say(tr("Only addresses that start with https:// work"), &text),
                None => {}
            },
            Field::SweepFolder => {
                let dir = text.trim().trim_matches('"').trim_end_matches('\\').to_string();
                let dir = if dir.ends_with(':') { format!("{dir}\\") } else { dir };
                if std::path::Path::new(&dir).is_dir() && !barok_core::sweep::protected(&dir) || dir.len() == 3 && std::path::Path::new(&dir).is_dir() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.sweep.folders.iter().any(|x| x.eq_ignore_ascii_case(&dir)) {
                            c.sweep.folders.push(dir)
                        }
                    });
                } else if !dir.is_empty() {
                    self.say(tr("There is no such folder"), &dir);
                }
            }
            Field::Name | Field::Font | Field::Github | Field::Sticky(_) => self.set_field(None),
        }
    }
    /// Fields that hold a setting take effect when they are left.
    pub fn commit_field(&mut self) {
        let Some(f) = self.st.field else { return };
        let t = self.st.draft(f).trim().to_string();
        match f {
            Field::Name => self.set(|c| c.general.name = t),
            Field::Sticky(i) => {
                if let Some(s) = self.st.stickies.get_mut(i as usize).filter(|s| s.text != t) {
                    s.text = t;
                    self.unsaved.stickies = true;
                    self.after(Tick::Save, 400);
                }
            }
            Field::Font => self.set(|c| c.look.font = t),
            Field::Github => {
                // A pasted address of the profile is fine too.
                let name = t.trim_end_matches('/').rsplit(['/', '@']).next().unwrap_or("").to_string();
                self.set(|c| c.feeds.github = name)
            }
            _ => {}
        }
    }

    /// The colour under the pointer, and the click that takes it.
    pub fn picked(&mut self, p: Option<(barok_core::color::Color, i32, i32, bool)>) {
        self.shown.picker = None;
        self.dirty |= topic::VIEW;
        let Some((c, x, y, taken)) = p else { return };
        let hex = c.hex();
        if taken {
            self.copy(&hex);
            self.keep(StashKind::Text(hex.clone()));
            self.say(tr("Copied"), &hex);
        } else {
            self.cursor_tip(hex, x, y);
        }
    }

    /// To-dos ticked off before today have done their duty.
    pub fn tidy(&mut self) {
        let today = self.st.today();
        self.st.todos.retain(|t| !(t.done && t.day < today));
        let old = self.st.now - 90 * 86400;
        self.st.own.retain(|e| e.start > old);
    }
}
