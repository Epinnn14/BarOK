//! Settings. Each page is a list of rows; every change applies at once.
use super::bar::{limit, utc};
use super::welcome::mark;
use crate::state::*;
use crate::ui::*;
use barok_core::config::*;
use barok_core::date::minutes;
use barok_core::i18n::{plural, tr};
use barok_core::release::Version;
use barok_core::usage::seats;
use barok_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 660.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Wallpaper => (g::PICTURE, tr("Wallpaper")),
        Page::Bar => (g::APPS, tr("Bar")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Ai => (g::BOLT, tr("AI limits")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Sweep => (g::DISK, tr("Sweep")),
        Page::Side => (g::PIN, tr("Sidebar")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::About => (g::INFO, tr("About")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let mut top = nav.cut_top(46.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(10.0);
    ui.text(barok_core::APP, top, 15.0, 600, c.text);
    nav.cut_top(4.0);
    ui.field(nav.cut_top(34.0), Field::SettingsFind, tr("Find a setting"), Some(g::SEARCH), 13.0);
    nav.cut_top(6.0);
    let find = ui.st.draft(Field::SettingsFind).trim().to_lowercase();
    let mut shown = 0;
    for x in Page::ALL.into_iter().filter(|x| !(ui.st.cfg.general.simple && *x == Page::Ai)) {
        if !find.is_empty() && !has(ui, x, &find) {
            continue;
        }
        shown += 1;
        let r = nav.cut_top(38.0).inset(0.0, 1.5);
        let on = x == p;
        let (gl, name) = page(x);
        if on {
            ui.out.ring = Some((r, 12.0));
        }
        ui.spot(r, name, 12.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
        if x == Page::About && ui.st.update.newer().is_some() {
            ui.p.circle(r.right() - 14.0, r.cy(), 3.5, c.accent);
        }
    }
    if shown == 0 {
        ui.text(tr("Nothing matches"), nav.cut_top(32.0).inset(11.0, 0.0), 13.0, 400, c.faint);
    }
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(42.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    ui.text(page(p).1, head, 20.0, 600, c.text);
    a.cut_top(8.0);
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true, found: None };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    rows(&mut List { ui, a, dry: false, found: None }, p);
}

/// Does a page, or anything on it, go by these words? The page is laid out without painting, and what its rows say is read.
fn has(ui: &mut Ui, p: Page, find: &str) -> bool {
    if page(p).1.to_lowercase().contains(find) {
        return true;
    }
    let mut l = List { ui, a: rect(0.0, 0.0, 600.0, 1e5), dry: true, found: Some(vec![]) };
    rows(&mut l, p);
    l.found.unwrap_or_default().iter().any(|t| t.to_lowercase().contains(find))
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
    /// What the rows say, when only that is wanted.
    found: Option<Vec<String>>,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn found(&mut self, words: &[&str]) {
        if let Some(f) = &mut self.found {
            f.extend(words.iter().filter(|w| !w.is_empty()).map(|w| w.to_string()));
        }
    }
    fn section(&mut self, s: &str) {
        self.found(&[s]);
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.found(&[title, sub]);
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = r.inset(ROW_PAD, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(r)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        self.choose(title, sub, &items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect::<Vec<_>>());
    }
    fn choose(&mut self, title: &str, sub: &str, items: &[(String, bool, Act)]) {
        if self.found.is_some() {
            let labels: Vec<&str> = items.iter().map(|i| i.0.as_str()).collect();
            self.found(&labels);
        }
        let w = items.iter().map(|i| self.ui.p.measure(&i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let from = self.ui.out.spots.len();
        self.ui.segments(r, items);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    /// A choice among many, which opens as a menu under the pointer.
    fn select(&mut self, title: &str, sub: &str, label: &str, widest: f32, menu: Menu) {
        let w = (widest + 52.0).min((self.a.w - 2.0 * ROW_PAD) * 0.5);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 16.0, w, 32.0);
        self.ui.p.icon(g::DOWN, rect(r.right() - 30.0, r.y, 20.0, r.h), 12.0, self.ui.c.dim);
        self.ui.button(r.inset(0.0, 0.0), None, label, Kind::Normal, Act::Open(What::Menu(menu))).detail = title.into();
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    /// A row with small buttons at its end.
    fn tools(&mut self, title: &str, sub: &str, buttons: &[(char, &str, Act)]) {
        let w = buttons.len() as f32 * 36.0;
        let Some(q) = self.row(title, sub, w) else { return };
        for (n, (glyph, label, act)) in buttons.iter().enumerate() {
            let r = rect(q.right() - w + n as f32 * 36.0 + 2.0, q.cy() - 16.0, 32.0, 32.0);
            self.ui.icon_button(r, *glyph, label, act.clone()).detail = title.into();
        }
    }
    /// Pictures to choose from, four to a row; a click puts one on the desktop.
    fn pictures(&mut self, paths: &[String]) {
        if paths.is_empty() {
            return self.note(tr("Looking for pictures…"));
        }
        for row in paths.chunks(4).take(4) {
            let r = self.a.cut_top(92.0);
            if self.dry {
                continue;
            }
            for (p, q) in row.iter().zip(r.columns(4, 8.0)) {
                let q = q.inset(0.0, 4.0);
                match self.ui.st.icon(&format!("wall:{p}")) {
                    Some(b) => self.ui.p.image(&b, q, 12.0, 1.0),
                    None => self.ui.p.fill(q, 12.0, self.ui.c.card),
                }
                let name = barok_platform::util::file_stem(p);
                let s = self.ui.spot(q, &name, 12.0, Act::Wallpaper(p.clone()));
                s.tip = Some(name);
            }
        }
    }
    fn note(&mut self, s: &str) {
        self.found(&[s]);
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

/// How high a row of [`themes`] is.
pub const THEME_ROW: f32 = 74.0;

/// The ready-made looks as small cards, `cols` to a row; a click puts one on.
pub fn themes(ui: &mut Ui, a: Rect, cols: usize) {
    use barok_core::color::{rgb, Color};
    use barok_core::themes::PRESETS;
    let c = ui.c;
    for (i, (p, r)) in PRESETS.iter().zip((0..PRESETS.len().div_ceil(cols)).flat_map(|row| rect(a.x, a.y + row as f32 * THEME_ROW, a.w, THEME_ROW).columns(cols, 8.0))).enumerate() {
        let r = r.inset(0.0, 4.0);
        let on = p.on(&ui.st.cfg);
        ui.p.fill(r, 14.0, c.card);
        if on {
            ui.p.stroke(r, 14.0, 2.0, c.accent);
        }
        let accent = Color::parse(p.accent).unwrap_or(c.accent);
        let light = p.theme == barok_core::config::Theme::Light || p.theme == barok_core::config::Theme::Auto && !c.dark;
        // A little bar in the colours and the finish of the look, with its pill.
        let bar = rect(r.x + 10.0, r.y + 10.0, r.w - 20.0, 24.0);
        let base = if light { rgb(0xeef0f4) } else { rgb(0x1c1f26) };
        match p.finish {
            Finish::Aurora => {
                let (h, _, _) = accent.hsl();
                let (s, l) = if light { (0.55, 0.88) } else { (0.5, 0.2) };
                ui.p.fill_gradient(bar, 12.0, &[(0.0, Color::from_hsl(h, s, l)), (1.0, Color::from_hsl(h + 70.0, s, l))], true);
            }
            Finish::Matte => ui.p.fill(bar, 12.0, base.mix(rgb(0x808080), 0.06)),
            _ => ui.p.fill(bar, 12.0, base),
        }
        if p.finish == Finish::Glossy {
            ui.p.fill_gradient(rect(bar.x, bar.y, bar.w, bar.h / 2.0), 12.0, &[(0.0, Color::WHITE.alpha(0.32)), (1.0, Color::WHITE.alpha(0.08))], false);
        }
        ui.p.fill(bar.center(bar.w * 0.36, 12.0), 6.0, accent);
        ui.p.circle(bar.x + 12.0, bar.cy(), 4.0, if light { rgb(0x9aa0a6) } else { rgb(0x5c6370) });
        ui.center(tr(p.name), rect(r.x, bar.bottom() + 4.0, r.w, r.bottom() - bar.bottom() - 6.0), 12.5, if on { 600 } else { 400 }, c.text);
        let s = ui.spot(r, tr(p.name), 14.0, Act::Theme(i));
        s.role = Role::Radio(on);
    }
}

/// After a theme or a style: the way back, until the settings close.
fn undo(l: &mut List) {
    if l.ui.st.look_undo.is_some() {
        l.button(tr("Changed your mind?"), tr("Back to the look from before"), tr("Undo"), Act::LookUndo);
    }
}

/// The styles of the bar as small cards with three islands each; a click puts one on.
fn bar_styles(ui: &mut Ui, a: Rect) {
    use barok_core::themes::BAR_STYLES;
    let c = ui.c;
    for (i, (b, r)) in BAR_STYLES.iter().zip(a.columns(BAR_STYLES.len(), 8.0)).enumerate() {
        let r = r.inset(0.0, 4.0);
        let on = b.on(&ui.st.cfg);
        ui.p.fill(r, 14.0, c.card);
        if on {
            ui.p.stroke(r, 14.0, 2.0, c.accent);
        }
        let gap = match b.spacing {
            Spacing::Apart => 5.0,
            Spacing::Close => 2.0,
            Spacing::Joined => 0.0,
        };
        let h = 16.0;
        let round = match b.shape {
            Shape::Round => h / 2.0,
            Shape::Soft => 5.0,
            Shape::Square => 2.0,
        };
        let widths = [18.0, 30.0, 18.0];
        let total: f32 = widths.iter().sum::<f32>() + gap * 2.0;
        let mut x = r.cx() - total / 2.0;
        for (k, w) in widths.into_iter().enumerate() {
            let q = rect(x, r.y + 14.0, w, h);
            ui.p.fill(q, round, if k == 1 { c.accent.alpha(0.55) } else { c.track });
            match b.outline {
                Outline::Soft => ui.p.stroke(q, round, 1.0, c.rim),
                Outline::Accent => ui.p.stroke(q, round, 1.2, c.accent),
                Outline::None => {}
            }
            x += w + gap;
        }
        ui.center(tr(b.name), rect(r.x, r.y + 36.0, r.w, r.h - 38.0), 12.5, if on { 600 } else { 400 }, c.text);
        let s = ui.spot(r, tr(b.name), 14.0, Act::BarStyle(i));
        s.role = Role::Radio(on);
    }
}

/// Switches the simple mode; switched on, the islands for people who write code leave the bar.
pub fn simple(c: &mut Config) {
    c.general.simple ^= true;
    if c.general.simple {
        c.bar.order.retain(|i| !i.developer());
    }
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::ShowDesktop => tr("Show desktop"),
        Island::Quick => tr("Quick settings"),
        Island::Music => tr("Music"),
        Island::Power => tr("Power"),
        Island::Sweep => tr("Sweep"),
    }
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::General => {
            l.section(tr("Basics"));
            let all = barok_core::i18n::locales();
            let label = barok_core::i18n::find(&cfg.general.language).map_or(tr("Auto"), |l| l.name());
            let widest = all.iter().map(|l| l.name()).chain([tr("Auto")]).map(|n| l.ui.p.measure(n, 13.0, 600)).fold(0.0, f32::max);
            l.select(tr("Language"), "", label, widest, Menu::Language);
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, tr("24 h") => Clock::H24, tr("12 h") => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.toggle(tr("Simple mode"), tr("Leaves out GitHub, AI limits and the gauges for the processor and memory"), cfg.general.simple, simple);
            l.section("Windows");
            l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Step aside for games"), tr("Hides the bar in full-screen games. Win and Alt+Tab follow your shortcut settings"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
        }
        Page::Look => {
            l.section(tr("Themes"));
            let rows = barok_core::themes::PRESETS.len().div_ceil(4) as f32;
            let r = l.a.cut_top(rows * THEME_ROW);
            if !l.dry {
                themes(l.ui, r, 4);
            }
            // The colour belongs with the looks: a theme sets one, and here it can be changed on its own.
            let r = l.a.cut_top(48.0);
            if !l.dry {
                accent(l.ui, r);
            }
            undo(l);
            l.note(tr("A start: each of these can still be changed below."));
            l.section(tr("Glass"));
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.pick(
                tr("Background"),
                tr("Live blurs what is behind; wallpaper costs less"),
                picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
            );
            if let Some(q) = l.row(tr("Tint"), tr("How strongly the glass is coloured"), 230.0) {
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
            }
            l.pick(
                tr("Finish"),
                tr("Glossy shines on top, matte is calmer, aurora lights the glass in two colours"),
                picks!(cfg.look.finish, look.finish; tr("Clear") => Finish::Clear, tr("Glossy") => Finish::Glossy, tr("Matte") => Finish::Matte, tr("Aurora") => Finish::Aurora),
            );
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            l.section(tr("Motion"));
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            l.section(tr("Share"));
            l.button(tr("Copy my look"), tr("Theme, colour, finish and bar style as one line of text"), tr("Copy"), Act::LookCopy);
            l.button(tr("Paste a look"), tr("From a line that starts with barok-look"), tr("Paste"), Act::LookPaste);
            l.section(tr("Motion and power"));
            l.toggle(tr("Save battery"), tr("Without the charger: a blurred wallpaper instead of live glass, and no animations"), cfg.look.saver, |c| c.look.saver ^= true);
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
        }
        Page::Wallpaper => {
            l.section(tr("Wallpaper"));
            l.pictures(&st.wallpapers);
            l.button(tr("A picture of your own"), tr("From anywhere on this PC"), tr("Choose"), Act::WallpaperPick);
            let w = &cfg.wallpaper;
            let folder = if w.folder.is_empty() { tr("Your Wallpapers folder and the pictures of Windows").to_string() } else { w.folder.clone() };
            l.button(tr("Pictures from"), &folder, tr("Choose folder"), Act::WallpaperFolder);
            if !w.folder.is_empty() {
                l.button(tr("Back to the usual pictures"), "", tr("Reset"), Act::Set(Rc::new(|c| c.wallpaper.folder.clear())));
            }
            l.pick(tr("Change by itself"), tr("To the next picture of the folder"), picks!(w.every, wallpaper.every; tr("Never") => 0, tr("Every hour") => 60, tr("Every day") => 1440));
            l.button(tr("Fit, colours and lock screen"), tr("In the settings of Windows"), tr("Open"), Act::Url("ms-settings:personalization-background".into()));
        }
        Page::Bar => {
            l.section(tr("Style"));
            let r = l.a.cut_top(THEME_ROW);
            if !l.dry {
                bar_styles(l.ui, r);
            }
            undo(l);
            l.pick(tr("Corners"), "", picks!(cfg.bar.shape, bar.shape; tr("Round") => Shape::Round, tr("Soft") => Shape::Soft, tr("Square") => Shape::Square));
            l.pick(
                tr("Spacing"),
                tr("Joined islands read as one bar"),
                picks!(cfg.bar.spacing, bar.spacing; tr("Apart") => Spacing::Apart, tr("Close") => Spacing::Close, tr("Joined") => Spacing::Joined),
            );
            l.pick(tr("Outline"), "", picks!(cfg.bar.outline, bar.outline; tr("Soft") => Outline::Soft, tr("Accent") => Outline::Accent, tr("None") => Outline::None));
            l.section(tr("Position"));
            l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
            l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
            l.pick(
                tr("Hide by itself"),
                tr("Touch the screen edge to bring it back"),
                picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
            );
            match cfg.bar.hide {
                Hide::Never => l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true),
                Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
                Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
            }
            l.section(tr("Islands"));
            l.button(tr("Arrange on the bar itself"), tr("Drag islands to move them, × takes one off, + adds one"), tr("Edit the bar"), Act::EditBar(true));
            l.note(tr("Drag islands along the bar to arrange them. AI limits and Sweep are switched on in their own pages."));
            l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            // Islands with a page of their own are switched there, so nothing is in two places.
            for i in Island::ALL.iter().copied().filter(|i| !i.fixed() && !matches!(i, Island::Tray | Island::Ai | Island::Sweep) && !(cfg.general.simple && i.developer())) {
                let on = cfg.bar.order.contains(&i);
                l.switch(island_name(i), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != i) } else { c.bar.order.push(i) })));
            }
            if cfg.bar.order.contains(&Island::Disk) {
                l.pick(tr("On the disk island"), "", picks!(cfg.bar.disk, bar.disk; tr("Free space") => DiskShows::Free, tr("Activity") => DiskShows::Activity));
            }
            l.section(tr("Apps"));
            l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
            if let Some(q) = l.row(tr("App icon size"), "", 250.0) {
                let size = cfg.bar.icon_size;
                let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
                let range = Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN;
                l.ui.slider(slider, (size - Bar::ICON_SIZE_MIN) / range, None, tr("App icon size"), Slide::IconSize);
                let color = l.ui.c.text;
                l.ui.right(&format!("{} px", size as u32), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
            }
            l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            l.toggle(tr("Badges on apps"), tr("How many notifications wait, the badges apps give themselves, and a ring while a download runs"), cfg.bar.badges, |c| c.bar.badges ^= true);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Home => {
            if cfg.sweep.pill {
                l.note(tr("With nothing else to say, the pill opens Sweep. The home panel opens from the date, or with Win+N."));
                l.section(tr("In the home panel"));
            } else {
                l.section(tr("What the pill opens"));
            }
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            if cfg.home.calendar {
                l.toggle(tr("Sticky notes"), tr("Two notes above the calendar, each can be pinned to a day"), cfg.home.stickies, |c| c.home.stickies ^= true);
            }
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.section(tr("Start"));
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; tr("4 s") => 4, tr("6 s") => 6, tr("10 s") => 10, tr("20 s") => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.section(tr("Reminders"));
            l.pick(
                tr("Before events"),
                tr("A card at the top right of the screen, for events and notes with a time"),
                picks!(cfg.alerts.remind, alerts.remind; tr("Off") => 0, tr("15 min") => 15, tr("30 min") => 30, tr("1 hour") => 60),
            );
            if !cfg.general.simple {
                l.section("T3 Code");
                l.pick(
                    tr("Agents"),
                    if st.found.t3.is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                    picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
                );
            }
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.section(tr("Taken over from Windows"));
            l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+N, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            // Set in the page of the sidebar; listed here with the others.
            let side_key = barok_core::shortcuts::Chord::parse(&cfg.side.key).filter(|_| cfg.side.on).map_or(String::new(), |c| c.name().replace('+', " + "));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + A", tr("Quick settings")),
                ("Win + N", tr("Notifications")),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Win + Ctrl + V", tr("Sound")),
                ("Alt + Tab", tr("Switch windows")),
                (side_key.as_str(), tr("Sidebar")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if k.is_empty() {
                    continue;
                }
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Ai => {
            l.section(tr("Where the numbers come from"));
            match st.found.t3 {
                Some(n) => {
                    let sub = format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits"));
                    l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true)
                }
                None => {
                    l.row("T3 Code", tr("Not on this PC. It knows the limits of all accounts you use in it"), 0.0);
                }
            }
            let (now, sub) = match (cfg.ai.claude, st.claude_ready, st.found.claude) {
                (true, true, _) => (Claude::Code, tr("Connected: limits update while you use it")),
                (true, _, true) => (Claude::App, tr("Claude Code also tells when limits start over")),
                (false, _, true) => (Claude::Off, tr("Nothing is read")),
                _ => (Claude::Off, tr("Reads your limits from Claude Code, never your account")),
            };
            let mut ways = vec![(tr("Off"), Claude::Off), (tr("App"), Claude::App), ("Claude Code", Claude::Code)];
            ways.retain(|w| w.1 != Claude::App || st.found.claude);
            l.choose("Claude", sub, &ways.into_iter().map(|(n, c)| (n.to_string(), now == c, Act::Claude(c))).collect::<Vec<_>>());
            l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
            for (i, s) in cfg.ai.sources.iter().enumerate() {
                let name = if s.starts_with("https://") { short_url(s) } else { barok_platform::util::file_stem(s) };
                let sub = match st.found.own.get(i) {
                    Some(0) => tr("No limits in there").to_string(),
                    Some(n) => plural(*n as u64, "account with limits", "accounts with limits"),
                    None => String::new(),
                };
                let gone = s.clone();
                l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
            }
            l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
            l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
            if !st.accounts.is_empty() {
                l.section(tr("Accounts"));
                for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
                    let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
                    let sub = if p.maker == p.name { used } else { format!("{}, {used}", p.maker) };
                    let to = |s: Seat| -> Change {
                        let id = p.id.clone();
                        Rc::new(move |c: &mut Config| {
                            c.ai.accounts.insert(id.clone(), s);
                        })
                    };
                    l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
                }
            }
            l.section(tr("On the bar"));
            l.pick(
                tr("How much to show"),
                tr("A click always shows everything"),
                picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
            );
            l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
            l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week));
            let on = cfg.bar.order.contains(&Island::Ai);
            l.switch(tr("Show this island"), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != Island::Ai) } else { c.bar.order.push(Island::Ai) })));
            l.section(tr("Notifications"));
            l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            if cfg.feeds.calendars.is_empty() {
                // The way to Google Calendar, step by step: Google hides the address well.
                l.note(tr("Connect Google Calendar:"));
                l.note(tr("1. Open its settings with the button below. On a computer: the phone app does not have them."));
                l.note(tr("2. On the left, under “Settings for my calendars”, click your calendar."));
                l.note(tr("3. Scroll down to “Integrate calendar” and copy “Secret address in iCal format”."));
                l.note(tr("4. Come back here and press Paste. Its events show in the home panel and in reminders."));
            }
            l.button("Google Calendar", tr("Its settings, in your browser"), tr("Open"), Act::Url("https://calendar.google.com/calendar/u/0/r/settings".into()));
            l.button(tr("Copied the address?"), tr("It is taken from the clipboard"), tr("Paste"), Act::CalendarPaste);
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.note(tr("Keep that address to yourself: whoever has it can see your events. Google updates it every few hours, so a new event can take a while to show."));
            if !cfg.general.simple {
                l.section(tr("Accounts"));
                l.field("GitHub", tr("Public contributions of this user, or your whole account once GitHub CLI is signed in"), Field::Github, tr("User name"));
            }
        }
        Page::Side => {
            l.toggle(tr("Sidebar"), tr("A small tab at the right edge of the screen opens it"), cfg.side.on, |c| c.side.on ^= true);
            l.pick(tr("Edge"), tr("Or drag the tab across the screen"), picks!(cfg.side.left, side.left; tr("Left") => true, tr("Right") => false));
            let middle = (cfg.side.at - 0.5).abs() < 0.01;
            let sub = if middle { tr("In the middle. Drag the tab up or down along the edge to move it") } else { tr("Where you left it. Drag the tab up or down along the edge to move it") };
            if middle {
                l.row(tr("Where the tab sits"), sub, 0.0);
            } else {
                l.button(tr("Where the tab sits"), sub, tr("Back to the middle"), Act::Set(Rc::new(|c| c.side.at = 0.5)));
            }
            let now = if cfg.side.key.is_empty() { tr("None").to_string() } else { cfg.side.key.clone() };
            l.field(tr("Keyboard shortcut"), &tr("Now: {}. Type another and press Enter; empty for none").replace("{}", &now), Field::SideKey, barok_core::shortcuts::KEY);
            if cfg.side.key != barok_core::shortcuts::KEY {
                l.button(tr("Back to Win+Alt+S"), "", tr("Reset"), Act::Set(Rc::new(|c| c.side.key = barok_core::shortcuts::KEY.into())));
            }
            l.section(tr("Buttons"));
            let last = cfg.side.items.len().saturating_sub(1);
            for (k, s) in cfg.side.items.iter().enumerate() {
                let kind = match s.kind {
                    barok_core::shortcuts::Kind::App => tr("App"),
                    barok_core::shortcuts::Kind::Folder => tr("Folder"),
                    barok_core::shortcuts::Kind::Web => tr("Website"),
                    barok_core::shortcuts::Kind::Action => tr("Action"),
                };
                let mut b = vec![];
                if k > 0 {
                    b.push((g::UP, tr("Move up"), Act::SideMove(k, -1)));
                }
                if k < last {
                    b.push((g::DOWN, tr("Move down"), Act::SideMove(k, 1)));
                }
                b.push((g::DELETE, tr("Remove"), Act::SideRemove(k)));
                l.tools(&super::side::name(st, s), kind, &b);
            }
            l.button(tr("Add a button"), tr("Apps, folders, websites and actions"), tr("Add"), Act::SideTab(Some(barok_core::shortcuts::Kind::App)));
            l.note(tr("In the sidebar itself, the + button adds and a right click on a button moves or removes it."));
        }
        Page::Sweep => {
            l.section(tr("Pill and bar"));
            l.toggle(tr("Memory and disk in the pill"), tr("When it has nothing else to say. A click opens Sweep"), cfg.sweep.pill, |c| c.sweep.pill ^= true);
            let on = cfg.bar.order.contains(&Island::Sweep);
            l.switch(tr("Show this island"), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != Island::Sweep) } else { c.bar.order.push(Island::Sweep) })));
            l.section(tr("Junk"));
            if cfg.sweep.folders.is_empty() {
                let home = std::env::var("USERPROFILE").unwrap_or_default();
                l.row(tr("Your user folder"), &home, 0.0);
            }
            for f in &cfg.sweep.folders {
                let gone = f.clone();
                l.button(f, "", tr("Remove"), Act::Set(Rc::new(move |c| c.sweep.folders.retain(|x| *x != gone))));
            }
            l.field(tr("Add a folder"), tr("Junk is looked for there instead of your user folder"), Field::SweepFolder, "C:\\…");
            let found = match (&st.sweep, st.sweep.groups.is_empty()) {
                (s, _) if s.scanning => tr("Looking for caches and build folders…").to_string(),
                (s, false) => tr("{} reclaimable").replace("{}", &crate::ui::bytes(s.junk())),
                _ => tr("Caches and build folders that tools make again").to_string(),
            };
            l.button(tr("Look for junk"), &found, tr("Look again"), Act::SweepScan);
            l.button(tr("Recycle Bin"), tr("What Sweep moves can be restored from there"), tr("Open"), Act::Url("shell:RecycleBinFolder".into()));
            l.section(tr("Where it comes from"));
            l.note(tr("Sweep follows eay-sweep by EAY Corp (MIT). It reads only the names and sizes of folders, never what is in a file, and nothing leaves this PC. Windows, programs and folders with keys are never touched."));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.note(tr("Login codes are forgotten when BarOK closes, unless you pin one. Notifications are only read while the home panel, the pill or login codes need them."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.section(tr("What goes online"));
            l.note(tr("GitHub is asked for new versions, unless you switch that off. The rest only if you switch it on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub, or your account through GitHub CLI once it is signed in. Sweep reads only names and sizes on this PC. Web searches open in your browser."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(barok_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::About => {
            l.section(barok_core::APP);
            let u = &st.update;
            let title = format!("{} {}", tr("Version"), Version::own());
            let last = || u.looked.map_or(String::new(), |t| tr("looked at {}").replace("{}", &st.clock(minutes(t))));
            match (&u.stage, u.newer()) {
                (Stage::Fetching(_) | Stage::Ready, _) => drop(l.row(&title, tr("Fetching the new version"), 0.0)),
                (_, Some(r)) => l.button(&title, &tr("BarOK {} is here").replace("{}", &r.version.to_string()), tr("See what is new"), Act::Open(What::Update)),
                (Stage::Looking, _) => drop(l.row(&title, tr("Looking for a new version…"), 0.0)),
                (Stage::Failed(e), _) => l.button(&title, e, tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) if u.looked.is_some() => l.button(&title, &format!("{} · {}", tr("This is the newest version"), last()), tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) => l.button(&title, "", tr("Look for a new one"), Act::LookForUpdate),
            }
            l.toggle(tr("Look for new versions"), tr("Asks GitHub a few times a day; nothing is installed by itself"), cfg.general.updates, |c| c.general.updates ^= true);
            l.button(tr("Back up the settings"), tr("Into a file in Documents, for another PC or for later"), tr("Save"), Act::SettingsExport);
            l.button(tr("Take settings from a file"), tr("Everything in it replaces what is set now"), tr("Choose"), Act::SettingsImport);
            l.button(tr("Report a problem"), tr("On GitHub, where BarOK is made"), tr("Open"), Act::Url(format!("https://github.com/{}/issues/new", barok_core::release::REPO)));
            let log = barok_platform::log::file().to_string_lossy().into_owned();
            l.button(tr("Log"), tr("What BarOK did and what went wrong, kept on this computer"), tr("Open"), Act::Url(log));
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

/// The colour: automatic (from the wallpaper), as in Windows, or one of a few.
fn accent(ui: &mut Ui, q: Rect) {
    let st = ui.st;
    let cur = st.cfg.look.accent.clone();
    let c = ui.c;
    let mut label = q;
    ui.text(tr("Colour"), label.cut_left(120.0).inset(4.0, 0.0), 13.0, 600, c.dim);
    let l = ui;
    let choices = ["", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| barok_core::color::readable(barok_core::color::rgb(c)));
        let col = own.or(barok_core::color::Color::parse(hex)).unwrap_or(st.accent);
        l.p.circle(r.cx(), r.cy(), 10.0, col);
        if !letter.is_empty() {
            l.center(letter, r, 11.0, 600, barok_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}
