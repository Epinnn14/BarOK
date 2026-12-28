//! The panels that open above the smaller islands.
use super::bar::*;
use crate::state::*;
use crate::ui::*;
use barok_core::config::{Count, Island, Seat};
use barok_core::date::{countdown, Date, DAY};
use barok_core::i18n::{capital, plural, span, tr, weekday, weekday_short};
use barok_core::usage::{seats, Plan, Window};
use barok_core::{rect, Rect};
use barok_platform::media::{Button, Cmd, Player};
use barok_platform::wins::Win;

const PAD: f32 = 18.0;
const TOP: usize = 6;
const TRANSPORT: f32 = 44.0;
/// One window among those of an app.
pub const PREVIEW: (f32, f32) = (230.0, 170.0);

pub fn size(st: &State, ctx: Ctx, w: &What) -> (f32, f32) {
    let max = ctx.h - 90.0;
    match w {
        What::Weather => (400.0, 376.0),
        What::Windows(id) => {
            let n = st.windows_on(id, ctx.monitor).len().max(1);
            let cols = n.min(4) as f32;
            let keys = if preview_player(st, id).is_some() { TRANSPORT } else { 0.0 };
            (cols * 236.0 + 20.0, (n.div_ceil(4) as f32 * 176.0 + 20.0 + keys).min(max))
        }
        What::Widget(i) => match i {
            Island::Memory | Island::Cpu => (340.0, PAD * 2.0 + 30.0 + 92.0 + 34.0 + TOP as f32 * 38.0),
            Island::Network => (340.0, PAD * 2.0 + 30.0 + 150.0 + 66.0),
            Island::Disk => (330.0, PAD * 2.0 + 34.0 + st.stats.disks.len().max(1) as f32 * 72.0 + 40.0),
            Island::Ai => (404.0, (PAD * 2.0 + 34.0 + if plans(st).next().is_none() { 210.0 } else { plans_height(st) - 10.0 }).min(max).min(620.0)),
            Island::Github => (420.0, github_height(st).min(max)),
            Island::Sweep => (super::sweep::W, super::sweep::height(st).min(max)),
            Island::ScreenTime => (350.0, PAD * 2.0 + 40.0 + 60.0 + 118.0 + 8.0 + 6.0 * 38.0),
            Island::Wallpaper => (440.0, 460.0f32.min(max)),
            Island::Music => (MUSIC_W, music_height(st).min(max)),
            Island::Apps => {
                let n = st.tasks_on(ctx.monitor).len().saturating_sub(ctx.apps).max(1);
                (n.min(5) as f32 * 84.0 + 24.0, (n.div_ceil(5) as f32 * 86.0 + 24.0).min(max))
            }
            _ => (300.0, 200.0),
        },
        _ => (300.0, 200.0),
    }
}

fn title(ui: &mut Ui, a: &mut Rect, s: &str, right: &str) {
    let mut h = a.cut_top(24.0);
    a.cut_top(6.0);
    let w = ui.p.measure(right, 12.5, 400) + 4.0;
    ui.right(right, h.cut_right(w), 12.5, 400, ui.c.dim);
    ui.text(s, h, 15.0, 600, ui.c.text);
}

pub fn draw(ui: &mut Ui, w: &What) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let i = match w {
        What::Weather => return weather(ui, a),
        What::Windows(id) => return app_windows(ui, id),
        What::Carried(h) => {
            if let Some(w) = st.wins.iter().find(|w| w.hwnd == *h) {
                preview(ui, w, ui.p.area(), false, None);
            }
            return;
        }
        What::Widget(i) => *i,
        _ => return,
    };
    match i {
        Island::Memory => {
            let s = &st.stats;
            let v = if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 } else { 0.0 };
            title(ui, &mut a, tr("Memory"), &format!("{} / {}", bytes(s.mem_used), bytes(s.mem_total)));
            big(ui, &mut a, v, tr("in use"));
            top(ui, a, true);
        }
        Island::Cpu => {
            title(ui, &mut a, tr("Processor"), "");
            let mut r = a.cut_top(80.0);
            a.cut_top(12.0);
            ui.card(r);
            r = r.inset(14.0, 12.0);
            ui.text(&percent(st.stats.cpu), r.cut_left(86.0), 26.0, 600, c.text);
            let mut h: Vec<f32> = st.cpu.iter().copied().collect();
            while h.len() < 60 {
                h.insert(0, 0.0);
            }
            ui.p.chart(r, &h, 2.0, load_color(&c, st.stats.cpu), true);
            top(ui, a, false);
        }
        Island::Network => {
            title(ui, &mut a, tr("Network"), if st.net.name.is_empty() { tr("Not connected") } else { &st.net.name });
            let r = a.cut_top(138.0);
            a.cut_top(12.0);
            ui.card(r);
            let peak = st.traffic.iter().flat_map(|t| [t.0, t.1]).fold(64.0 * 1024.0, f32::max);
            for (k, col) in [(0, c.accent), (1, c.good)] {
                let mut h: Vec<f32> = st.traffic.iter().map(|t| if k == 0 { t.0 } else { t.1 } / peak).collect();
                while h.len() < 60 {
                    h.insert(0, 0.0);
                }
                ui.p.chart(r.inset(12.0, 16.0), &h, 2.0, col, k == 0);
            }
            ui.right(&speed(peak as f64), rect(r.x, r.y + 5.0, r.w - 10.0, 14.0), 10.5, 400, c.faint);
            for (r, (l, v, col)) in a.columns(2, 10.0).into_iter().zip([(tr("Download"), st.stats.down, c.accent), (tr("Upload"), st.stats.up, c.good)]) {
                ui.card(r);
                ui.p.circle(r.x + 17.0, r.y + 21.0, 4.0, col);
                ui.text(l, rect(r.x + 28.0, r.y + 11.0, r.w - 34.0, 18.0), 12.0, 400, c.dim);
                ui.text(&speed(v), rect(r.x + 14.0, r.y + 31.0, r.w - 20.0, 22.0), 15.0, 600, c.text);
            }
        }
        Island::Disk => {
            title(ui, &mut a, tr("Disks"), "");
            a.cut_top(4.0);
            for d in &st.stats.disks {
                let r = a.cut_top(72.0).inset(0.0, 4.0);
                ui.card(r);
                let mut q = r.inset(14.0, 11.0);
                let name = if d.label.is_empty() { format!("{} {}:", tr("Disk"), d.letter) } else { format!("{} ({}:)", d.label, d.letter) };
                let mut t = q.cut_top(20.0);
                ui.right(&format!("{} · {}", tr("{} active").replace("{}", &percent(d.busy)), tr("{} free").replace("{}", &bytes(d.free))), t.cut_right(180.0), 12.0, 400, c.dim);
                ui.text(&name, t, 13.0, 600, c.text);
                let b = rect(q.x, q.bottom() - 10.0, q.w, 7.0);
                let v = 1.0 - d.free as f32 / d.total.max(1) as f32;
                ui.p.fill(b, 3.5, c.track);
                ui.p.fill(rect(b.x, b.y, (b.w * v).max(7.0), b.h), 3.5, load_color(&c, v));
                ui.spot(r, &name, 16.0, Act::Url(format!("{}:\\", d.letter)));
            }
            a.cut_top(6.0);
            ui.button(a.cut_top(34.0), None, tr("Free up space"), Kind::Normal, Act::Url("ms-settings:storagesense".into()));
        }
        Island::Ai => limits(ui, a),
        Island::Music => music(ui, a),
        Island::Github => github(ui, a),
        Island::Sweep => super::sweep::draw(ui, a),
        Island::ScreenTime => screen(ui, a),
        Island::Wallpaper => {
            title(ui, &mut a, tr("Wallpaper"), "");
            a.cut_top(4.0);
            let foot = a.cut_bottom(34.0);
            a.cut_bottom(10.0);
            ui.button(foot, None, tr("Personalisation"), Kind::Normal, Act::Url("ms-settings:personalization-background".into()));
            ui.out.body = Some((a, st.wallpapers.len().div_ceil(3) as f32 * 88.0));
        }
        Island::Apps => {
            let tasks = st.tasks_on(ui.ctx.monitor);
            let rest = &tasks[ui.ctx.apps.min(tasks.len())..];
            for (n, t) in rest.iter().enumerate() {
                let r = rect(12.0 + (n % 5) as f32 * 84.0, 12.0 + (n / 5) as f32 * 86.0, 84.0, 86.0).inset(2.0, 2.0);
                let name = st.app_name(&t.id);
                let s = ui.spot(r, &name, 14.0, Act::App(t.id.clone()));
                s.alt = Act::Open(What::Menu(Menu::App(t.id.clone())));
                ui.picture(&IconRef::App(t.id.clone()), rect(r.cx() - 18.0, r.y + 12.0, 36.0, 36.0));
                ui.center(&name, rect(r.x + 4.0, r.bottom() - 26.0, r.w - 8.0, 18.0), 11.5, 400, c.text);
                if !t.windows.is_empty() {
                    let col = if st.alert(t) { c.warn } else { c.accent };
                    ui.p.fill(rect(r.cx() - 3.0, r.y + 51.0, 6.0, 3.0), 1.5, col);
                }
            }
        }
        _ => {}
    }
}

const MUSIC_W: f32 = 400.0;
const PLAYER_H: f32 = 116.0;
/// Rows that show before the list scrolls.
const NEXT_ROWS: usize = 7;
const NEXT_ROW: f32 = 52.0;
const NEXT_HEAD: f32 = 40.0;
const OPEN_H: f32 = 36.0;

fn music_height(st: &State) -> f32 {
    let body = if st.track.is_some() { PLAYER_H + 10.0 + NEXT_HEAD + NEXT_ROWS as f32 * NEXT_ROW + 12.0 } else { 150.0 };
    PAD * 2.0 + body + 10.0 + OPEN_H
}

/// The player the panel offers to open, found by the name in the settings.
fn player_app(st: &State) -> Option<&barok_platform::apps::App> {
    let name = st.cfg.music.player.trim().to_lowercase();
    if name.is_empty() {
        return None;
    }
    st.apps.iter().find(|a| a.name.to_lowercase() == name).or_else(|| st.apps.iter().find(|a| a.name.to_lowercase().starts_with(&name)))
}

/// What is playing, what comes after it, and the way to the player.
fn music(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut open = a.cut_bottom(OPEN_H);
    a.cut_bottom(10.0);
    let name = st.cfg.music.player.trim();
    match player_app(st) {
        Some(app) => {
            ui.button(open, Some(g::MUSIC), &tr("Open {}").replace("{}", &app.name), Kind::Normal, Act::App(app.id.clone()));
        }
        None if !name.is_empty() => {
            open.cut_top(8.0);
            ui.center(&tr("{} was not found among your apps").replace("{}", name), open, 12.0, 400, c.faint);
        }
        None => {}
    }
    if st.track.is_none() {
        ui.empty(a, g::MUSIC, tr("Nothing is playing"), "");
        return;
    }
    super::home::media(ui, a.cut_top(PLAYER_H));
    a.cut_top(10.0);
    up_next(ui, a);
}

/// The songs the player will play next, as the player lists them; a click plays one now.
fn up_next(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.p.fill(r, 16.0, c.card);
    let mut a = r.inset(12.0, 6.0);
    let mut head = a.cut_top(NEXT_HEAD);
    head.cut_left(4.0);
    if let Queue::Live(l) = &st.queue {
        use barok_core::aeri::{Ask, Repeat};
        let tint = music_color(st);
        let keys = [
            (Ask::Like, if l.liked { g::HEART_FILL } else { g::HEART }, l.liked, tr("Like")),
            (Ask::Repeat, if l.repeat == Repeat::One { g::REPEAT_ONE } else { g::REPEAT }, l.repeat != Repeat::Off, tr("Repeat")),
            (Ask::Shuffle, g::SHUFFLE, l.shuffle, tr("Shuffle")),
        ];
        for (ask, glyph, on, label) in keys {
            let k = head.cut_right(34.0).center(30.0, 30.0);
            if on {
                ui.p.fill(k, 15.0, tint.alpha(0.18));
            }
            ui.p.icon(glyph, k, 15.0, if on { tint.mix(c.text, 0.25) } else { c.dim });
            let s = ui.spot(k, label, 15.0, Act::Aeri(ask));
            s.value = if on { 1.0 } else { 0.0 };
        }
        head.cut_right(6.0);
        let title_w = ui.p.measure(tr("Up next"), 16.0, 700) + 10.0;
        let n = barok_core::i18n::plural(l.up_next.len() as u64, "song", "songs");
        ui.text(&n, rect(head.x + title_w, head.y + 2.0, (head.w - title_w).max(0.0), head.h), 12.0, 400, c.faint);
    }
    ui.text(tr("Up next"), head, 16.0, 700, c.text);
    let songs = match &st.queue {
        Queue::Asking => return,
        Queue::Off => {
            let name = if st.cfg.music.player.trim().is_empty() { "Aeri" } else { st.cfg.music.player.trim() };
            let say = tr("To see what plays next, turn on Stream Deck in the settings of {}").replace("{}", name);
            let w = a.w - 24.0;
            let h = ui.p.shared().measure(&say, 12.5, 400, Some(w)).1;
            ui.p.icon(g::INFO, rect(a.x, a.y + 18.0, a.w, 22.0), 18.0, c.faint);
            ui.para(&say, rect(a.x + 12.0, a.y + 48.0, w, h + 2.0), 12.5, c.dim);
            return;
        }
        Queue::Live(l) => &l.up_next,
    };
    if songs.is_empty() {
        ui.center(tr("Nothing comes after this song"), a.center(a.w, 24.0), 12.5, 400, c.dim);
        return;
    }
    // The rows scroll on their own, under the heading.
    ui.out.body = Some((rect(a.x, a.y, a.w, a.h), songs.len() as f32 * NEXT_ROW));
}

/// One song to come: its cover, title, artist and length, and a key to take it out.
fn upcoming(ui: &mut Ui, row: Rect, song: &barok_core::aeri::Upcoming) {
    let (st, c) = (ui.st, ui.c);
    let (artist, title) = barok_core::songs::tidy(&song.artist, &song.title);
    let title = if title.is_empty() { song.title.clone() } else { title };
    let artist = if artist.is_empty() { tr("Unknown artist").to_string() } else { artist };
    let s = ui.spot(row.inset(0.0, 3.0), &title, 10.0, Act::Jump(song.index, song.id.clone()));
    s.detail = artist.clone();
    let mut q = row.inset(4.0, 6.0);
    let cover = q.cut_left(q.h).center(40.0, 40.0);
    match song.cover.as_ref().and_then(|u| st.icon(&format!("{}{u}", crate::icons::COVER))) {
        Some(b) => ui.p.image(&b, cover, 6.0, 1.0),
        None => {
            ui.p.fill(cover, 6.0, c.track);
            ui.p.icon(g::MUSIC, cover, 14.0, c.faint);
        }
    }
    q.cut_left(12.0);
    let x = q.cut_right(30.0);
    ui.icon_button(x.center(28.0, 28.0), g::CLOSE, tr("Remove"), Act::Unqueue(song.index, song.id.clone()));
    if let Some(d) = song.duration {
        q.cut_right(6.0);
        ui.right(&countdown(d as i64), q.cut_right(42.0), 13.0, 600, c.dim);
    }
    q.cut_right(10.0);
    ui.text(&title, rect(q.x, q.y + 1.0, q.w, 21.0), 14.0, 700, c.text);
    ui.text(&artist, rect(q.x, q.y + 21.0, q.w, 18.0), 12.5, 600, c.dim);
}

fn big(ui: &mut Ui, a: &mut Rect, v: f32, what: &str) {
    let c = ui.c;
    let r = a.cut_top(80.0);
    a.cut_top(12.0);
    ui.card(r);
    let mut q = r.inset(16.0, 0.0);
    let ring = q.cut_left(56.0);
    ui.p.ring(ring.cx(), ring.cy(), 24.0, 6.0, v, load_color(&c, v), c.track);
    q.cut_left(16.0);
    ui.text(&percent(v), rect(q.x, q.cy() - 25.0, q.w, 32.0), 26.0, 600, c.text);
    ui.text(what, rect(q.x, q.cy() + 7.0, q.w, 18.0), 12.5, 400, c.dim);
}

/// Small loads with a digit after the point, or everything would be 0%.
fn share(v: f32) -> String {
    let p = v * 100.0;
    let s = if p < 9.95 { format!("{p:.1}") } else { format!("{p:.0}") };
    barok_core::i18n::percent(if barok_core::i18n::decimal_comma() { s.replace('.', ",") } else { s })
}
fn top(ui: &mut Ui, mut a: Rect, memory: bool) {
    let (st, c) = (ui.st, ui.c);
    ui.text(if memory { tr("Takes the most memory") } else { tr("Works the hardest") }, a.cut_top(28.0), 12.5, 600, c.dim);
    a.cut_top(6.0);
    for p in st.top.iter().take(TOP) {
        let mut r = a.cut_top(38.0);
        ui.picture(&IconRef::App(p.exe.clone()), r.cut_left(26.0).center(24.0, 24.0));
        r.cut_left(10.0);
        ui.right(&if memory { bytes(p.memory) } else { share(p.cpu) }, r.cut_right(74.0), 12.5, 600, c.text);
        ui.text(&st.app_name(&p.exe), r, 13.0, 400, c.text);
    }
}

fn weather(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(w) = &st.weather else { return };
    let town = st.cfg.weather.town.as_ref().map_or("", |t| t.name.as_str());
    let mut h = a.cut_top(64.0);
    ui.p.text(sky_glyph(w.sky, w.day), h.cut_left(60.0), Ui::style(42.0, 400, c.text, barok_compose::Align::Left));
    h.cut_left(8.0);
    ui.text(&degrees(st, w.temp), h.cut_left(84.0), 38.0, 600, c.text);
    ui.right(town, rect(h.x, h.y + 10.0, h.w, 22.0), 15.0, 600, c.text);
    ui.right(sky_name(w.sky), rect(h.x, h.y + 32.0, h.w, 18.0), 12.5, 400, c.dim);
    a.cut_top(8.0);
    let row = a.cut_top(24.0).columns(3, 4.0);
    for (r, (l, v)) in
        row.into_iter().zip([(tr("Feels like"), degrees(st, w.feels)), (tr("Wind"), format!("{:.0} {}", w.wind, tr("km/h"))), (tr("Humidity"), barok_core::i18n::percent(w.humidity.round()))])
    {
        let lw = ui.p.measure(l, 12.0, 400) + 5.0;
        ui.text(l, r, 12.0, 400, c.faint);
        ui.text(&v, rect(r.x + lw, r.y, r.w - lw, r.h), 12.0, 600, c.dim);
    }
    a.cut_top(10.0);
    let hours = a.cut_top(92.0);
    ui.card(hours);
    for (r, (h, t, s, rain)) in hours.inset(8.0, 8.0).columns(7, 0.0).into_iter().zip(w.hours.iter().step_by(2)) {
        ui.center(&st.clock(*h as i64 * 60), rect(r.x, r.y, r.w, 16.0), 10.8, 400, c.faint);
        ui.p.text(sky_glyph(*s, (6..21).contains(h)), rect(r.x, r.y + 18.0, r.w, 24.0), Ui::style(17.0, 400, c.text, barok_compose::Align::Center));
        ui.center(&degrees(st, *t), rect(r.x, r.y + 43.0, r.w, 18.0), 13.0, 600, c.text);
        ui.center(&if *rain >= 10.0 { barok_core::i18n::percent(rain.round()) } else { String::new() }, rect(r.x, r.y + 61.0, r.w, 14.0), 10.5, 400, c.accent);
    }
    a.cut_top(10.0);
    let (lo, hi) = w.days.iter().take(5).fold((f32::MAX, f32::MIN), |m, d| (m.0.min(d.1), m.1.max(d.2)));
    for (n, (d, l, h, s)) in w.days.iter().take(5).enumerate() {
        let mut r = a.cut_top(27.0);
        let name = if n == 0 { tr("Today").to_string() } else { capital(weekday(d.weekday())) };
        ui.text(&name, r.cut_left(108.0), 13.0, 400, c.text);
        ui.p.text(sky_glyph(*s, true), r.cut_left(34.0), Ui::style(15.0, 400, c.text, barok_compose::Align::Center));
        ui.right(&degrees(st, *l), r.cut_left(38.0), 12.5, 400, c.dim);
        ui.right(&degrees(st, *h), r.cut_right(36.0), 12.5, 600, c.text);
        let b = rect(r.x + 10.0, r.cy() - 2.5, r.w - 14.0, 5.0);
        let k = (hi - lo).max(1.0);
        ui.p.fill(b, 2.5, c.track);
        ui.p.fill_gradient(rect(b.x + b.w * (l - lo) / k, b.y, (b.w * (h - l) / k).max(5.0), 5.0), 2.5, &[(0.0, c.accent), (1.0, c.warn)], true);
    }
}
fn sky_name(s: barok_core::feeds::Sky) -> &'static str {
    use barok_core::feeds::Sky::*;
    match s {
        Clear => tr("Clear"),
        Partly => tr("Partly cloudy"),
        Cloudy => tr("Cloudy"),
        Fog => tr("Fog"),
        Rain => tr("Rain"),
        Snow => tr("Snow"),
        Storm => tr("Storm"),
    }
}

/// What a limit is on, in words.
pub fn window_name(w: &Window) -> String {
    match w.length / DAY {
        _ if !w.label.is_empty() => &w.label,
        _ if w.length == 0 => tr("Limit"),
        0 | 1 => tr("Session"),
        2..=10 => tr("Week"),
        _ => tr("Month"),
    }
    .to_string()
}
/// The accounts of the panel.
fn plans(st: &State) -> impl Iterator<Item = &Plan> {
    st.accounts.iter().zip(seats(&st.cfg.ai, &st.accounts)).filter(|x| x.1 != Seat::Hidden).map(|x| x.0)
}
const HEAD: f32 = 30.0;
const LIMIT: f32 = 44.0;
const LINE: f32 = 20.0;
/// The worst that is about to happen to an account.
fn trouble(p: &Plan, now: i64) -> Option<String> {
    let soon = p.windows.iter().filter(|w| w.used < 99.5).filter_map(|w| Some((w.runs_out(now)?, w)));
    soon.min_by_key(|s| s.0).map(|(s, w)| format!("{}: {}", window_name(w), tr("at this pace runs out in {}").replace("{}", &span(s))))
}
fn plan_height(p: &Plan, now: i64) -> f32 {
    let lines = trouble(p, now).is_some() as u8 + (p.spare > 0) as u8;
    26.0 + HEAD + p.windows.len() as f32 * LIMIT + lines as f32 * LINE + 10.0
}
fn plans_height(st: &State) -> f32 {
    plans(st).map(|p| plan_height(p, utc(st))).sum()
}

fn limits(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let gear = rect(a.right() - 26.0, a.y - 3.0, 30.0, 30.0);
    let what = if st.cfg.ai.count == Count::Left { tr("what is left") } else { tr("what is used") };
    let w = ui.p.measure(tr("AI limits"), 15.0, 600) + 9.0;
    ui.text(what, rect(a.x + w, a.y + 1.0, a.w - w - 30.0, 24.0), 12.5, 400, ui.c.faint);
    title(ui, &mut a, tr("AI limits"), "");
    ui.icon_button(gear, g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::Ai)));
    a.cut_top(4.0);
    if plans(st).next().is_none() {
        let foot = a.cut_bottom(36.0);
        ui.empty(a, g::BOLT, tr("No numbers yet"), tr("Choose where they should come from"));
        ui.button(foot, None, tr("Choose sources"), Kind::Normal, Act::Open(What::Settings(Page::Ai)));
        return;
    }
    ui.out.body = Some((a, plans_height(st)));
}
fn plan(ui: &mut Ui, r: Rect, p: &Plan) {
    let (st, c, now) = (ui.st, ui.c, utc(ui.st));
    ui.card(r);
    let mut q = r.inset(15.0, 13.0);
    let mut h = q.cut_top(HEAD).inset(0.0, 1.0);
    h.h = 22.0;
    // The program of that service lends its icon, if it is here.
    let app = st.apps.iter().find(|a| a.name.eq_ignore_ascii_case(&p.maker)).or_else(|| st.apps.iter().find(|a| a.name.starts_with(&p.maker)));
    let icon = h.cut_left(22.0);
    match app {
        Some(a) => ui.picture(&IconRef::App(a.id.clone()), icon),
        None => letter(ui.p, &c, &p.maker, icon),
    }
    h.cut_left(9.0);
    if now - p.seen > 1800 {
        let old = tr("Last seen {} ago").replace("{}", &span(now - p.seen));
        let w = ui.p.measure(&old, 11.5, 400) + 4.0;
        ui.right(&old, h.cut_right(w), 11.5, 400, c.faint);
    }
    let w = ui.p.measure(&p.name, 14.0, 600).min(h.w) + 7.0;
    ui.text(&p.name, h.cut_left(w), 14.0, 600, c.text);
    if p.name != p.maker {
        ui.text(&p.maker, h, 12.0, 400, c.faint);
    }
    for w in &p.windows {
        let mut l = q.cut_top(LIMIT);
        let w = w.current(now);
        let v = w.used / 100.0;
        let shown = st.cfg.ai.shown(v);
        let mut t = l.cut_top(20.0);
        ui.right(&percent(shown), t.cut_right(42.0), 13.0, 600, if v > 0.8 { load_color(&c, v) } else { c.text });
        let left = w.resets_at - now;
        let when = match left {
            _ if w.resets_at == 0 => String::new(),
            1.. => tr("resets in {}").replace("{}", &span(left)),
            _ => tr("just reset").into(),
        };
        let long = ui.p.measure(&when, 12.0, 400) + 6.0;
        ui.right(&when, t.cut_right(long), 12.0, 400, c.faint);
        ui.text(&window_name(&w), t, 13.0, 400, c.dim);
        let bar = rect(l.x, l.y + 5.0, l.w, 7.0);
        ui.p.fill(bar, 3.5, load_track(&c, v));
        if shown > 0.0 {
            ui.p.fill(rect(bar.x, bar.y, (bar.w * shown.min(1.0)).max(7.0), 7.0), 3.5, load_color(&c, v));
        }
        // Where an even pace would be by now.
        if let Some(g) = w.gone(now) {
            let x = bar.x + bar.w * st.cfg.ai.shown(g);
            ui.p.fill(rect(x.clamp(bar.x + 1.0, bar.right() - 3.0), bar.y - 2.0, 2.0, 11.0), 1.0, c.text.alpha(0.55));
        }
    }
    if let Some(t) = trouble(p, now) {
        ui.text(&t, q.cut_top(LINE), 12.0, 400, c.warn);
    }
    if p.spare > 0 {
        ui.text(&plural(p.spare as u64, "reset left to use", "resets left to use"), q.cut_top(LINE), 12.0, 400, c.dim);
    }
}

const WEEKS: i64 = 24;
const DAY_LABELS: f32 = 30.0;
const COMMIT_ROWS: usize = 6;
const COMMIT_ROW: f32 = 40.0;
const REPO_ROW: f32 = 44.0;
const PROFILE: f32 = 52.0;
const LEGEND: f32 = 22.0;
const TABS: f32 = 42.0;
const FOOT: f32 = 46.0;
const CONNECT: f32 = 98.0;

/// The panel's own width, less its margins: what the grid of days is fitted to.
fn github_cell() -> f32 {
    (420.0 - PAD * 2.0 - DAY_LABELS + 3.0) / WEEKS as f32
}
/// No contributions on GitHub this week, but commits here: likely in private repositories GitHub does not count.
fn private_hint(st: &State) -> bool {
    let today = st.today();
    let week: u32 = st.github.iter().filter(|d| d.0 > today.add(-7) && d.0 <= today).map(|d| d.2).sum();
    st.profile.is_none() && week == 0 && !st.commits.is_empty()
}
fn commit_rows(st: &State) -> f32 {
    if st.commits.is_empty() {
        36.0
    } else {
        st.commits.len().min(COMMIT_ROWS) as f32 * COMMIT_ROW
    }
}
fn github_height(st: &State) -> f32 {
    let grid = 68.0 + 16.0 + 7.0 * github_cell() + LEGEND;
    match &st.profile {
        Some(p) => {
            let list = if st.github_repos { p.repos.len().max(1) as f32 * REPO_ROW } else { commit_rows(st) };
            PAD * 2.0 + PROFILE + grid + TABS + list + FOOT
        }
        None if st.cfg.feeds.github.is_empty() || st.github.is_empty() => 260.0 + CONNECT,
        None => {
            let hint = if private_hint(st) { 42.0 } else { 0.0 };
            PAD * 2.0 + 30.0 + grid + 24.0 + commit_rows(st) + hint + CONNECT
        }
    }
}

/// Who is signed in, the year's total, and a bell for what waits on GitHub.
fn github_head(ui: &mut Ui, a: &mut Rect, p: &barok_core::github::Profile) {
    let (st, c) = (ui.st, ui.c);
    let mut h = a.cut_top(PROFILE).cut_top(42.0);
    let bell = h.cut_right(36.0).center(34.0, 34.0);
    let what = if p.unread > 0 { plural(p.unread as u64, "unread notification", "unread notifications") } else { tr("Notifications").to_string() };
    let s = ui.icon_button(bell, g::BELL, &what, Act::Url("https://github.com/notifications".into()));
    s.tip = Some(what.clone());
    if p.unread > 0 {
        let n = if p.unread > 9 { "9+".to_string() } else { p.unread.to_string() };
        let w = (ui.p.measure(&n, 10.0, 700) + 8.0).max(16.0);
        let dot = rect(bell.right() - w + 2.0, bell.y - 1.0, w, 16.0);
        ui.p.fill(dot, 8.0, c.accent);
        ui.center(&n, dot, 10.0, 700, c.on_accent);
    }
    let pic = h.cut_left(42.0);
    match p.avatar.as_ref().and_then(|u| st.icon(&format!("{}{u}", crate::icons::AVATAR))) {
        Some(b) => ui.p.image(&b, pic, 21.0, 1.0),
        None => letter(ui.p, &c, &p.login, pic),
    }
    h.cut_left(12.0);
    let name = if p.name.is_empty() { &p.login } else { &p.name };
    ui.text(name, rect(h.x, h.y + 2.0, h.w - 8.0, 20.0), 15.0, 600, c.text);
    let sub = format!("@{} · {}", p.login, plural(p.year as u64, "contribution", "contributions"));
    ui.text(&sub, rect(h.x, h.y + 23.0, h.w - 8.0, 16.0), 12.0, 400, c.dim);
    let s = ui.spot(rect(pic.x, pic.y, h.right() - pic.x, pic.h), name, 10.0, Act::Url(format!("https://github.com/{}", p.login)));
    s.detail = sub;
}

fn github(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let profile = st.profile.as_ref();
    let user = profile.map_or(st.cfg.feeds.github.as_str(), |p| p.login.as_str());
    match profile {
        Some(p) => github_head(ui, &mut a, p),
        None => title(ui, &mut a, "GitHub", user),
    }
    if profile.is_none() && (user.is_empty() || st.github.is_empty()) {
        let mut top = a;
        top.h -= CONNECT;
        ui.empty(rect(top.x, top.y, top.w, top.h - 46.0), g::CODE, if user.is_empty() { tr("Whose contributions?") } else { tr("Nothing to show yet") }, tr("Enter a user name in settings"));
        ui.button(rect(top.x, top.bottom() - 36.0, top.w, 36.0), None, tr("Open settings"), Kind::Normal, Act::Open(What::Settings(Page::Feeds)));
        connect(ui, a.cut_bottom(CONNECT));
        return;
    }
    let today = st.today();
    let sum = |n: i64| st.github.iter().filter(|d| d.0 > today.add(-n) && d.0 <= today).map(|d| d.2 as u64).sum::<u64>();
    let mut stats = vec![(tr("Today"), sum(1)), (tr("Week"), sum(7)), (tr("Streak"), streak(st, today))];
    if let Some(p) = profile {
        stats.push((tr("Year"), p.year as u64));
    }
    let row = a.cut_top(56.0).columns(stats.len(), 8.0);
    for (r, (l, v)) in row.into_iter().zip(stats) {
        ui.card(r);
        ui.text(&v.to_string(), rect(r.x + 13.0, r.y + 7.0, r.w - 20.0, 24.0), 18.0, 600, c.text);
        ui.text(l, rect(r.x + 13.0, r.y + 31.0, r.w - 20.0, 16.0), 11.5, 400, c.dim);
    }
    a.cut_top(12.0);

    // Months over the weeks they begin in, weekdays beside the rows.
    let monday = st.cfg.general.week_starts_monday;
    let first = today.week_start(monday).add(-(WEEKS - 1) * 7);
    let cell = github_cell();
    let months = a.cut_top(16.0);
    let mut grid = a.cut_top(7.0 * cell);
    let days = grid.cut_left(DAY_LABELS);
    let mut shown = 0u8;
    for w in 0..WEEKS {
        let d = first.add(w * 7);
        let starts = (0..7).map(|i| d.add(i)).find(|x| x.d == 1).map(|x| x.m);
        let m = if w == 0 { Some(d.m) } else { starts };
        if let Some(m) = m.filter(|m| *m != shown) {
            shown = m;
            let name: String = barok_core::i18n::month(m).chars().take(3).collect();
            ui.text(&name, rect(grid.x + w as f32 * cell, months.y, cell * 4.0, months.h), 11.0, 400, c.faint);
        }
    }
    for r in 0..7usize {
        // Rows run Monday to Sunday, or Sunday to Saturday; Monday, Wednesday and Friday are named.
        let wd = if monday { r } else { (r + 6) % 7 };
        if matches!(wd, 0 | 2 | 4) {
            ui.text(weekday_short(wd), rect(days.x, grid.y + r as f32 * cell, days.w, cell - 3.0), 10.5, 400, c.faint);
        }
    }
    for d in &st.github {
        let n = d.0.days() - first.days();
        if n >= 0 && d.0 <= today {
            let r = rect(grid.x + (n / 7) as f32 * cell, grid.y + (n % 7) as f32 * cell, cell - 3.0, cell - 3.0);
            ui.p.fill(r, 3.4, level_color(&c, d.1));
            if d.0 == today {
                ui.p.stroke(r.inset(-1.5, -1.5), 4.4, 1.5, c.text.alpha(0.55));
            }
            let what = format!("{}: {}", capital(&barok_core::i18n::long_date(d.0)), plural(d.2 as u64, "contribution", "contributions"));
            let day = d.0.key();
            let s = ui.spot(r, &what, 3.4, Act::Url(format!("https://github.com/{user}?tab=overview&from={day}&to={day}")));
            s.tip = Some(what.clone());
            s.glow = None;
        }
    }
    // What the shades mean, under the grid's right edge as on GitHub.
    let mut legend = a.cut_top(LEGEND).cut_bottom(14.0);
    let more = ui.p.measure(tr("More"), 10.5, 400) + 4.0;
    ui.right(tr("More"), legend.cut_right(more), 10.5, 400, c.faint);
    legend.cut_right(4.0);
    for l in (0..5u8).rev() {
        let r = legend.cut_right(cell - 3.0);
        ui.p.fill(rect(r.x, legend.y + (14.0 - r.w) / 2.0, r.w, r.w), 2.6, level_color(&c, l));
        legend.cut_right(3.0);
    }
    legend.cut_right(1.0);
    let less = ui.p.measure(tr("Less"), 10.5, 400) + 4.0;
    ui.right(tr("Less"), legend.cut_right(less), 10.5, 400, c.faint);

    match profile {
        Some(p) => {
            let tabs = a.cut_top(TABS).cut_top(34.0);
            ui.segments(tabs, &[(tr("Commits").to_string(), !st.github_repos, Act::GithubRepos(false)), (tr("Repositories").to_string(), st.github_repos, Act::GithubRepos(true))]);
            let foot = a.cut_bottom(FOOT).cut_bottom(36.0);
            if st.github_repos {
                repos(ui, &mut a, p);
            } else {
                commits(ui, &mut a, user);
            }
            let [l, r] = foot.columns(2, 8.0)[..] else { return };
            ui.button(l, Some(g::LINK), &plural(p.pull_requests as u64, "pull request", "pull requests"), Kind::Normal, Act::Url("https://github.com/pulls".into()));
            ui.button(r, Some(g::INFO), &plural(p.issues as u64, "issue", "issues"), Kind::Normal, Act::Url("https://github.com/issues".into()));
        }
        None => {
            ui.text(tr("Recent commits"), a.cut_top(24.0), 13.0, 600, c.dim);
            let place = a.cut_bottom(CONNECT);
            commits(ui, &mut a, user);
            if private_hint(st) {
                a.cut_top(6.0);
                ui.para(tr("Commits to private repositories count on GitHub only if your profile shows private contributions"), rect(a.x, a.y, a.w, 36.0), 11.5, c.faint);
            }
            connect(ui, place);
        }
    }
}

/// What was committed on this computer lately, newest first.
fn commits(ui: &mut Ui, a: &mut Rect, user: &str) {
    let (st, c) = (ui.st, ui.c);
    if st.commits.is_empty() {
        ui.text(tr("No commits in the last two weeks"), a.cut_top(36.0), 12.5, 400, c.faint);
    }
    for commit in st.commits.iter().take(COMMIT_ROWS) {
        let row = a.cut_top(COMMIT_ROW);
        let mut q = row.inset(2.0, 3.0);
        let when = super::home::ago(st, commit.at);
        let w = ui.p.measure(&when, 11.5, 400) + 6.0;
        ui.right(&when, rect(q.right() - w, q.y, w, 16.0), 11.5, 400, c.faint);
        ui.text(&commit.repo, rect(q.x, q.y, q.w - w - 8.0, 16.0), 11.5, 600, c.accent);
        q.cut_top(16.0);
        ui.text(&commit.subject, rect(q.x, q.y, q.w, 18.0), 13.0, 400, c.text);
        let s = ui.spot(row, &commit.subject, 8.0, Act::Url(format!("https://github.com/{user}/{}", commit.repo)));
        s.detail = format!("{}, {}", commit.repo, when);
    }
}

/// The repositories pushed to last, with their language, stars and whether they are private.
fn repos(ui: &mut Ui, a: &mut Rect, p: &barok_core::github::Profile) {
    let (st, c) = (ui.st, ui.c);
    if p.repos.is_empty() {
        ui.text(tr("No repositories yet"), a.cut_top(REPO_ROW), 12.5, 400, c.faint);
    }
    for repo in &p.repos {
        let row = a.cut_top(REPO_ROW);
        let mut q = row.inset(2.0, 4.0);
        let when = super::home::ago(st, repo.pushed);
        let w = ui.p.measure(&when, 11.5, 400) + 6.0;
        ui.right(&when, rect(q.right() - w, q.y, w, 18.0), 11.5, 400, c.faint);
        let mut top = rect(q.x, q.y, q.w - w - 8.0, 18.0);
        let nw = ui.p.measure(&repo.name, 13.5, 600) + 4.0;
        ui.text(&repo.name, top.cut_left(nw.min(top.w)), 13.5, 600, c.text);
        if repo.private {
            top.cut_left(6.0);
            let tw = ui.p.measure(tr("Private"), 10.5, 400) + 14.0;
            let tag = top.cut_left(tw.min(top.w));
            ui.p.stroke(tag.inset(0.5, 1.0), 8.0, 1.0, c.faint);
            ui.center(tr("Private"), tag, 10.5, 400, c.dim);
        }
        q.cut_top(21.0);
        let mut info = rect(q.x, q.y, q.w, 16.0);
        let mut said = vec![];
        if let Some((lang, col)) = &repo.language {
            let dot = info.cut_left(10.0);
            ui.p.circle(dot.x + 4.5, dot.y + 8.0, 4.5, barok_core::color::Color::parse(col).unwrap_or(c.faint));
            info.cut_left(4.0);
            let lw = ui.p.measure(lang, 11.5, 400) + 12.0;
            ui.text(lang, info.cut_left(lw.min(info.w)), 11.5, 400, c.dim);
            said.push(lang.clone());
        }
        if repo.stars > 0 {
            ui.p.icon(g::STAR, info.cut_left(14.0), 10.0, c.dim);
            info.cut_left(3.0);
            ui.text(&repo.stars.to_string(), info, 11.5, 400, c.dim);
            said.push(format!("★ {}", repo.stars));
        }
        let s = ui.spot(row, &repo.name, 8.0, Act::Url(format!("https://github.com/{}/{}", p.login, repo.name)));
        said.push(when);
        if repo.private {
            said.insert(0, tr("Private").to_string());
        }
        s.detail = said.join(", ");
    }
}

/// How to let BarOK see the whole account: GitHub's own command line, signed in once.
fn connect(ui: &mut Ui, mut a: Rect) {
    let c = ui.c;
    a.cut_top(10.0);
    ui.card(a);
    let mut q = a.inset(12.0, 10.0);
    let row = q.cut_bottom(32.0);
    ui.para(tr("Connect GitHub CLI to see private work, pull requests and notifications"), rect(q.x, q.y, q.w, q.h - 4.0), 12.0, c.dim);
    let [l, r] = row.columns(2, 8.0)[..] else { return };
    ui.button(l, Some(g::DOWNLOAD), tr("Get GitHub CLI"), Kind::Normal, Act::Url("https://cli.github.com".into()));
    ui.button(r, Some(g::COPY), tr("Copy sign-in command"), Kind::Normal, Act::Copy("gh auth login".into()));
}
fn streak(st: &State, today: Date) -> u64 {
    let n = |d: Date| st.github.iter().find(|x| x.0 == d).map_or(0, |x| x.2);
    // Today does not break the streak until it is over.
    let start = if n(today) > 0 { 0 } else { 1 };
    (start..400i64).take_while(|i| n(today.add(-i)) > 0).count() as u64
}

fn screen(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    let day = today.add(st.screen_day);
    let mut h = a.cut_top(34.0);
    a.cut_top(6.0);
    if st.screen_day < 0 {
        ui.icon_button(h.cut_right(30.0).center(28.0, 28.0), g::RIGHT, tr("Next day"), Act::ScreenDay(st.screen_day + 1));
    } else {
        h.cut_right(30.0);
    }
    ui.icon_button(h.cut_right(30.0).center(28.0, 28.0), g::LEFT, tr("Previous day"), Act::ScreenDay(st.screen_day - 1));
    let name = match st.screen_day {
        0 => tr("Today").to_string(),
        -1 => tr("Yesterday").to_string(),
        _ => barok_core::i18n::long_date(day),
    };
    ui.text(tr("Screen time"), h, 15.0, 600, c.text);
    let mut t = a.cut_top(60.0);
    ui.text(&span(st.screen.total(day)), rect(t.x, t.y, t.w, 34.0), 28.0, 600, c.text);
    ui.text(&name, rect(t.x, t.y + 35.0, t.w, 18.0), 12.5, 400, c.dim);
    t = a.cut_top(118.0);
    a.cut_top(8.0);
    let first = day.week_start(st.cfg.general.week_starts_monday);
    let week: Vec<_> = (0..7).map(|i| first.add(i)).collect();
    let max = week.iter().map(|d| st.screen.total(*d)).max().unwrap_or(0).max(3600) as f32;
    for (d, r) in week.into_iter().zip(t.columns(7, 8.0)) {
        let v = st.screen.total(d) as f32 / max;
        let bar = rect(r.x + 4.0, r.y, r.w - 8.0, r.h - 24.0);
        ui.p.fill(bar, 8.0, c.card);
        let q = rect(bar.x, bar.bottom() - (bar.h * v).max(if v > 0.0 { 8.0 } else { 0.0 }), bar.w, (bar.h * v).max(8.0));
        if v > 0.0 {
            ui.p.fill(q, 8.0, if d == day { c.accent } else { c.accent.alpha(0.38) });
        }
        ui.center(
            weekday_short(d.weekday()).trim_end_matches('.'),
            rect(r.x - 4.0, r.bottom() - 19.0, r.w + 8.0, 16.0),
            11.0,
            if d == day { 600 } else { 400 },
            if d == day { c.text } else { c.faint },
        );
        if d <= today {
            ui.spot(r, &format!("{}: {}", weekday(d.weekday()), span(st.screen.total(d))), 9.0, Act::ScreenDay(d.days() - today.days())).role = Role::Radio(d == day);
        }
    }
    let top = st.screen.top(day, 6);
    if top.is_empty() {
        ui.text(tr("Nothing recorded that day"), a.cut_top(38.0), 13.0, 400, c.faint);
    }
    for (id, s) in top {
        let mut r = a.cut_top(38.0);
        ui.picture(&IconRef::App(id.clone()), r.cut_left(26.0).center(24.0, 24.0));
        r.cut_left(10.0);
        ui.right(&span(s), r.cut_right(74.0), 12.5, 600, c.text);
        ui.text(&st.app_name(&id), r, 13.0, 400, c.text);
    }
}

/// A preview represents the whole app. Never guess between two sessions or use the current player as a fallback.
fn preview_player<'a>(st: &'a State, id: &str) -> Option<&'a Player> {
    if !st.cfg.home.media || st.players.is_empty() {
        return None;
    }
    let windows = st.wins.iter().filter_map(|w| Some((st.owner.get(&w.hwnd)?.as_str(), w.aumid.as_str(), w.exe.as_str())));
    let mut matches = st.players.iter().filter(|p| barok_core::tasks::media_owner(&p.app, windows.clone()) == Some(id));
    let p = matches.next()?;
    (matches.next().is_none() && (p.can_prev || p.can_play_pause || p.can_next)).then_some(p)
}

/// All windows of one app, as live pictures.
fn app_windows(ui: &mut Ui, id: &str) {
    let (st, c) = (ui.st, ui.c);
    let list = st.windows_on(id, ui.ctx.monitor);
    let mut area = ui.p.area();
    let player = preview_player(st, id);
    if let Some(p) = player {
        let keys = area.cut_bottom(TRANSPORT).offset(0.0, -10.0);
        let cmd = |b| Cmd::Preview(p.key, b);
        let toggle = if p.playing { Button::Pause } else { Button::Play };
        super::home::transport_keys(ui, keys, p.playing, p.can_prev.then(|| cmd(Button::Previous)), p.can_play_pause.then(|| cmd(toggle)), p.can_next.then(|| cmd(Button::Next)));
    }
    let rows = list.len().div_ceil(4).max(1);
    let step = ((area.h - 20.0) / rows as f32).min(176.0);
    for (n, w) in list.iter().enumerate() {
        let r = rect(13.0 + (n % 4) as f32 * 236.0, 13.0 + (n / 4) as f32 * step, PREVIEW.0, step - 6.0);
        let on = w.hwnd == st.active;
        if on {
            ui.p.fill(r, 15.0, c.accent.alpha(0.18));
        }
        ui.spot(r, &w.title, 15.0, Act::Window(w.hwnd)).role = Role::Radio(on);
        preview(ui, w, r, true, player);
    }
}
/// The name of a window and what it looks like now. `closes`: with a button for that.
fn preview(ui: &mut Ui, w: &Win, r: Rect, closes: bool, player: Option<&Player>) {
    let mut h = rect(r.x + 10.0, r.y + 4.0, r.w - 14.0, 28.0);
    let x = h.cut_right(26.0);
    if closes {
        ui.icon_button(x.center(24.0, 24.0), g::CLOSE, &format!("{} {}", tr("Close"), w.title), Act::CloseWindow(w.hwnd));
    }
    ui.text(&w.title, h, 12.0, 400, ui.c.text);
    let shot = rect(r.x + 8.0, r.y + 34.0, r.w - 16.0, r.h - 42.0);
    if shot.h <= 0.0 {
        return;
    }
    ui.p.fill(shot, 9.0, ui.c.card);
    if !w.minimized {
        ui.out.thumbs.push((w.hwnd, shot));
    } else if let Some(id) = ui.st.owner.get(&w.hwnd) {
        if let (Some(p), Some(t), Some(cover)) = (player, &ui.st.track, &ui.st.cover) {
            if shot.h > 24.0 && p.app.eq_ignore_ascii_case(&t.app) {
                let side = (shot.h - 16.0).min(104.0);
                let tint = music_color(ui.st);
                ui.p.fill_gradient(shot, 9.0, &[(0.0, tint.alpha(0.26)), (1.0, tint.alpha(0.08))], true);
                ui.p.image(&cover.1, shot.center(side, side), 10.0, 1.0);
                return;
            }
        }
        ui.picture(&IconRef::App(id.clone()), shot.center(40.0, 40.0));
    }
}

pub fn body(ui: &mut Ui, w: &What) {
    let st = ui.st;
    let mut a = ui.p.area();
    if *w == What::Widget(Island::Music) {
        if let Queue::Live(l) = &st.queue {
            for song in &l.up_next {
                upcoming(ui, a.cut_top(NEXT_ROW), song);
            }
        }
        return;
    }
    if *w == What::Widget(Island::Sweep) {
        return super::sweep::body(ui);
    }
    if *w == What::Widget(Island::Ai) {
        let all: Vec<_> = plans(st).cloned().collect();
        for p in &all {
            let r = a.cut_top(plan_height(p, utc(st)));
            plan(ui, rect(r.x, r.y, r.w, r.h - 10.0), p);
        }
        return;
    }
    if *w != What::Widget(Island::Wallpaper) {
        return;
    }
    for row in st.wallpapers.chunks(3) {
        for (p, r) in row.iter().zip(a.cut_top(88.0).columns(3, 8.0)) {
            let r = rect(r.x, r.y, r.w, r.h - 8.0);
            match st.icon(&format!("wall:{p}")) {
                Some(b) => ui.p.image(&b, r, 12.0, 1.0),
                None => ui.p.fill(r, 12.0, ui.c.card),
            }
            let name = barok_platform::util::file_stem(p);
            ui.spot(r, &name, 12.0, Act::Wallpaper(p.clone()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> State {
        let mut st = State::new(Default::default(), barok_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.owner.insert(1, "Player".into());
        st.wins.push(Win { hwnd: 1, title: "Other.exe".into(), aumid: "Player.Id".into(), exe: r"C:\Apps\Player.exe".into(), pid: 1, minimized: false, monitor: 1 });
        for (key, app) in [(1, "Other.exe"), (2, "player.EXE")] {
            st.players.push(Player { key, app: app.into(), playing: key == 1, can_play_pause: true, can_prev: false, can_next: false });
        }
        st
    }

    #[test]
    fn shared_executable_does_not_target_another_profile() {
        let mut st = example();
        st.owner.insert(2, "Work".into());
        st.wins.push(Win { hwnd: 2, aumid: "Work.Id".into(), ..st.wins[0].clone() });
        assert!(preview_player(&st, "Player").is_none());
        assert!(preview_player(&st, "Work").is_none());
        st.players[1].app = "Work.Id".into();
        assert!(preview_player(&st, "Player").is_none());
        assert_eq!(preview_player(&st, "Work").unwrap().key, 2);
    }

    #[test]
    fn preview_targets_the_owner_even_when_paused() {
        let mut st = example();
        assert_eq!(preview_player(&st, "Player").unwrap().key, 2);
        assert!(preview_player(&st, "Unrelated").is_none());
        for name in ["PLAYER.ID", "player", r"C:\Apps\Player.exe"] {
            st.players[1].app = name.into();
            assert_eq!(preview_player(&st, "Player").unwrap().key, 2);
        }
        st.players.pop();
        assert!(preview_player(&st, "Player").is_none());
    }

    #[test]
    fn preview_has_no_controls_for_ambiguous_disabled_or_read_only_sessions() {
        let mut st = example();
        st.players[0].app = "Player.exe".into();
        assert!(preview_player(&st, "Player").is_none());
        st.players.pop();
        st.cfg.home.media = false;
        assert!(preview_player(&st, "Player").is_none());
        st.cfg.home.media = true;
        st.players[0].can_play_pause = false;
        assert!(preview_player(&st, "Player").is_none());
        st.players[0].can_next = true;
        assert!(preview_player(&st, "Player").is_some());
    }

    #[test]
    fn preview_reserves_one_row_per_app_and_respects_screen_height() {
        let mut st = example();
        let mut ctx = Ctx { w: 1366.0, h: 768.0, monitor: 1, apps: 1 };
        let what = What::Windows("Player".into());
        let height = size(&st, ctx, &what).1;
        st.cfg.home.media = false;
        assert_eq!(height, size(&st, ctx, &what).1 + TRANSPORT);
        st.cfg.home.media = true;
        ctx.h = 300.0;
        assert_eq!(size(&st, ctx, &what).1, 210.0);
    }
}
