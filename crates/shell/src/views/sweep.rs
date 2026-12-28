//! Sweep, after eay-sweep (https://github.com/Eay-Core/eay-sweep): where the space on the disk goes, how much
//! memory is in use, and the caches and build folders that can go to the Recycle Bin.
use super::bar::{disk_share, percent, ram_share, system_disk, SWEEP_DISK, SWEEP_RAM};
use crate::state::*;
use crate::ui::*;
use barok_core::color::{rgb, Color};
use barok_core::i18n::{plural, tr};
use barok_core::sweep::Group;
use barok_core::{rect, Rect};

pub const W: f32 = 440.0;
const PAD: f32 = 18.0;
const HEAD: f32 = 34.0;
const SPACE: f32 = 176.0;
const CARDS: f32 = 84.0;
const JUNK_HEAD: f32 = 46.0;
const FOOT: f32 = 50.0;
const ROW: f32 = 56.0;
const FOLDER: f32 = 26.0;
const FOLDERS_SHOWN: usize = 12;
/// What is in use but not junk, in the ring of the disk.
const REST: Color = SWEEP_DISK;
/// Amber, eay-sweep's colour for junk and for what cleans it.
const JUNK: Color = SWEEP_RAM;
/// Dark text on amber.
const ON_JUNK: Color = rgb(0x1A1206);

fn fixed() -> f32 {
    PAD * 2.0 + HEAD + 12.0 + SPACE + 10.0 + CARDS + 12.0 + JUNK_HEAD + FOOT
}
fn group_height(st: &State, g: &Group) -> f32 {
    let open = if st.sweep.open == Some(g.kind) {
        let shown = g.folders.len().min(FOLDERS_SHOWN);
        shown as f32 * FOLDER + if g.folders.len() > shown { FOLDER } else { 0.0 } + 8.0
    } else {
        0.0
    };
    ROW + open + 6.0
}
fn list_height(st: &State) -> f32 {
    if st.sweep.groups.is_empty() {
        return 70.0;
    }
    st.sweep.groups.iter().map(|g| group_height(st, g)).sum()
}
pub fn height(st: &State) -> f32 {
    fixed() + list_height(st)
}

/// `C:\Users\me\x` as `~\x`, which is shorter and says the same.
fn short(path: &str) -> String {
    match std::env::var("USERPROFILE") {
        Ok(home) if path.len() > home.len() && path[..home.len()].eq_ignore_ascii_case(&home) => format!("~{}", &path[home.len()..]),
        _ => path.to_string(),
    }
}

/// A button in eay-sweep's amber.
fn amber(ui: &mut Ui, r: Rect, label: &str, act: Act) {
    ui.p.fill(r, 12.0, JUNK);
    ui.center(label, r.inset(10.0, 0.0), 13.0, 600, ON_JUNK);
    ui.spot(r, label, 12.0, act);
}

/// A small square with a symbol, as on the cards of eay-sweep.
fn tile(ui: &mut Ui, r: Rect, glyph: char, col: Color) {
    ui.p.fill(r, 8.0, col.alpha(0.16));
    ui.p.icon(glyph, r, 13.0, col);
}

pub fn draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let s = &st.sweep;

    // Name, and what can be done from anywhere in it.
    let mut h = a.cut_top(HEAD);
    ui.icon_button(h.cut_right(34.0).center(32.0, 32.0), g::HOME, tr("Home"), Act::Open(What::Home));
    h.cut_right(4.0);
    let again = ui.icon_button(h.cut_right(34.0).center(32.0, 32.0), g::REFRESH, tr("Look again"), Act::SweepScan);
    again.tip = Some(tr("Look again").into());
    tile(ui, h.cut_left(32.0).center(32.0, 32.0), g::DISK, JUNK);
    h.cut_left(10.0);
    ui.text(tr("Sweep"), rect(h.x, h.y, h.w, 18.0), 15.0, 600, c.text);
    ui.text(tr("Storage manager"), rect(h.x, h.y + 18.0, h.w, 16.0), 11.5, 400, c.dim);
    a.cut_top(12.0);

    // The disk Windows is on: junk, everything else, and what is free.
    let card = a.cut_top(SPACE);
    ui.card(card);
    let mut q = card.inset(14.0, 12.0);
    let mut top = q.cut_top(30.0);
    tile(ui, top.cut_left(28.0).center(28.0, 28.0), g::DISK, JUNK);
    top.cut_left(10.0);
    let disk = system_disk(st);
    let name = disk.map_or("C:".to_string(), |d| if d.label.is_empty() { format!("{}:", d.letter) } else { format!("{} ({}:)", d.label, d.letter) });
    ui.text(tr("Space used"), rect(top.x, top.y - 1.0, top.w, 15.0), 11.5, 400, c.dim);
    ui.text(&name, rect(top.x, top.y + 14.0, top.w, 17.0), 13.0, 600, c.text);
    q.cut_top(8.0);
    let foot = q.cut_bottom(16.0);
    let bar = q.cut_bottom(14.0).cut_top(6.0);
    let (total, free) = disk.map_or((0, 0), |d| (d.total, d.free));
    let used = total.saturating_sub(free);
    let junk = s.junk().min(used);
    let mut ring = q.cut_left(92.0);
    ring = ring.center(84.0, 84.0);
    let share = |b: u64| b as f32 / total.max(1) as f32;
    ui.p.arc(ring.cx(), ring.cy(), 36.0, 10.0, 0.0, 1.0, c.track);
    ui.p.arc(ring.cx(), ring.cy(), 36.0, 10.0, 0.0, share(junk), JUNK);
    ui.p.arc(ring.cx(), ring.cy(), 36.0, 10.0, share(junk) + 0.006, share(used), REST);
    ui.center(&percent(disk_share(st)), ring, 14.0, 600, c.text);
    q.cut_left(12.0);
    ui.text(&bytes(used), q.cut_top(30.0), 24.0, 600, c.text);
    q.cut_top(2.0);
    for (col, label, b) in [(JUNK, tr("Junk"), junk), (REST, tr("Everything else"), used - junk), (c.track, tr("Free"), free)] {
        let mut r = q.cut_top(18.0);
        ui.p.circle(r.x + 4.0, r.cy(), 4.0, col);
        r.cut_left(14.0);
        ui.right(&percent(share(b)), r.cut_right(40.0), 11.5, 400, c.faint);
        ui.right(&bytes(b), r.cut_right(74.0), 11.5, 400, c.dim);
        ui.text(label, r, 12.0, 400, c.text);
    }
    ui.p.fill(bar, 3.0, c.track);
    ui.p.fill(rect(bar.x, bar.y, (bar.w * share(used)).max(6.0), bar.h), 3.0, JUNK);
    ui.text(&format!("{} · {}", name, tr("{} free").replace("{}", &bytes(free))), foot, 11.5, 400, c.dim);
    a.cut_top(10.0);

    // Memory, and how much the junk adds up to.
    let [mem, reclaim] = a.cut_top(CARDS).columns(2, 10.0)[..] else { return };
    ui.card(mem);
    let mut q = mem.inset(14.0, 12.0);
    let r = q.cut_right(44.0).center(44.0, 44.0);
    ui.p.ring(r.cx(), r.cy(), 18.0, 5.0, ram_share(st), JUNK, c.track);
    ui.text(tr("Memory"), q.cut_top(16.0), 11.5, 400, c.dim);
    ui.text(&percent(ram_share(st)), q.cut_top(26.0), 20.0, 600, c.text);
    ui.text(&format!("{} / {}", bytes(st.stats.mem_used), bytes(st.stats.mem_total)), q.cut_top(16.0), 11.5, 400, c.dim);
    ui.card(reclaim);
    let mut q = reclaim.inset(14.0, 12.0);
    ui.text(tr("Reclaimable junk"), q.cut_top(16.0), 11.5, 400, c.dim);
    let (big, small) = match (s.scanning && s.groups.is_empty(), s.groups.is_empty()) {
        (true, _) => ("…".to_string(), tr("Looking for caches and build folders…").to_string()),
        (false, true) => (bytes(0), tr("No junk found").to_string()),
        (false, false) => (bytes(s.junk()), plural(s.groups.iter().map(|g| g.folders.len()).sum::<usize>() as u64, "folder", "folders")),
    };
    ui.text(&big, q.cut_top(26.0), 20.0, 600, JUNK);
    ui.text(&small, q.cut_top(16.0), 11.5, 400, c.dim);
    a.cut_top(12.0);

    // The junk, by kind.
    let mut h = a.cut_top(JUNK_HEAD).cut_top(40.0);
    if !s.groups.is_empty() {
        let every = s.chosen.len() == s.groups.len();
        let label = if every { tr("Clear") } else { tr("Select all") };
        let w = ui.p.measure(label, 13.0, 600) + 24.0;
        ui.button(h.cut_right(w).center(w, 30.0), None, label, Kind::Quiet, Act::SweepEvery(!every));
    }
    let title = if s.groups.is_empty() { tr("Junk").to_string() } else { tr("{} reclaimable").replace("{}", &bytes(s.junk())) };
    ui.text(&title, rect(h.x, h.y + 1.0, h.w, 20.0), 14.0, 600, c.text);
    match s.done {
        Some(d) if d.moved > 0 => ui.text(&tr("Freed {}").replace("{}", &bytes(d.freed)), rect(h.x, h.y + 22.0, h.w, 16.0), 11.5, 400, c.good),
        _ => ui.text(tr("Tools and apps make these again when needed"), rect(h.x, h.y + 22.0, h.w, 16.0), 11.5, 400, c.dim),
    }

    // What to do with what is chosen.
    let foot = a.cut_bottom(FOOT).cut_bottom(40.0);
    let (n, b) = s.picked();
    if s.cleaning {
        ui.center(tr("Moving to the Recycle Bin…"), foot, 12.5, 400, c.dim);
    } else if s.asking {
        let mut f = foot;
        let move_w = ui.p.measure(tr("Move"), 13.0, 600) + 36.0;
        amber(ui, f.cut_right(move_w), tr("Move"), Act::SweepClean);
        f.cut_right(8.0);
        let cancel_w = ui.p.measure(tr("Cancel"), 13.0, 600) + 32.0;
        ui.button(f.cut_right(cancel_w), None, tr("Cancel"), Kind::Normal, Act::SweepCancel);
        f.cut_right(10.0);
        let what = format!("{} · {}", plural(n as u64, "folder", "folders"), bytes(b));
        ui.para(&tr("Move {} to the Recycle Bin?").replace("{}", &what), f, 12.0, c.text);
    } else if n > 0 && !s.scanning {
        let what = format!("{} · {}", plural(n as u64, "folder", "folders"), bytes(b));
        amber(ui, foot, &tr("Move {} to the Recycle Bin").replace("{}", &what), Act::SweepClean);
    } else {
        ui.p.fill(foot, 12.0, c.track);
        let why = if s.scanning { tr("Looking for caches and build folders…") } else { tr("Choose what can go") };
        ui.center(why, foot, 12.5, 400, c.faint);
    }

    ui.out.body = Some((a, list_height(st)));
}

/// The kinds of junk, each with its folders when opened. Drawn in the part that scrolls.
pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let s = &st.sweep;
    let mut a = ui.p.area();
    if s.groups.is_empty() {
        let say = if s.scanning { tr("Looking for caches and build folders…") } else { tr("No junk found") };
        ui.center(say, a.cut_top(60.0), 12.5, 400, c.faint);
        return;
    }
    for grp in &s.groups {
        let mut all = a.cut_top(group_height(st, grp));
        all.cut_bottom(6.0);
        ui.card(all);
        let mut row = all.cut_top(ROW).inset(12.0, 0.0);
        let on = s.chosen.contains(&grp.kind);
        let open = s.open == Some(grp.kind);
        let more = if open { tr("Hide folders") } else { tr("Show folders") };
        let mw = ui.p.measure(more, 12.0, 400) + 26.0;
        let show = row.cut_right(mw);
        let label = tr(grp.kind.label());
        let sub = format!("{} · {}", plural(grp.folders.len() as u64, "folder", "folders"), bytes(grp.bytes));
        // Box, name and size are one switch; showing the folders is another.
        let pick = row;
        let boxr = row.cut_left(20.0).center(20.0, 20.0);
        if on {
            ui.p.fill(boxr, 6.0, JUNK);
            ui.p.icon(g::CHECK, boxr, 11.0, ON_JUNK);
        } else {
            ui.p.stroke(boxr.inset(0.75, 0.75), 6.0, 1.5, c.faint);
        }
        row.cut_left(12.0);
        let dot = row.cut_left(10.0);
        ui.p.circle(dot.x + 4.0, row.cy() - 8.0, 4.0, rgb(grp.kind.hue()));
        ui.text(label, rect(row.x, row.cy() - 17.0, row.w - 4.0, 18.0), 13.0, 600, c.text);
        ui.text(&sub, rect(row.x - 10.0, row.cy() + 2.0, row.w + 6.0, 16.0), 11.5, 400, c.dim);
        let sp = ui.spot(pick, label, 10.0, Act::SweepChoose(grp.kind));
        sp.role = Role::Toggle(on);
        sp.detail = sub.clone();
        sp.glow = None;
        let mut m = show.center(show.w, 30.0);
        ui.p.icon(if open { g::UP } else { g::RIGHT }, m.cut_left(16.0), 10.0, c.dim);
        ui.text(more, m, 12.0, 400, c.dim);
        ui.spot(show.center(show.w, 34.0), more, 10.0, Act::SweepOpen(grp.kind)).detail = label.into();
        if open {
            let mut list = all.inset(14.0, 0.0);
            for (path, b) in grp.folders.iter().take(FOLDERS_SHOWN) {
                let mut r = list.cut_top(FOLDER);
                ui.right(&bytes(*b), r.cut_right(80.0), 11.5, 400, c.dim);
                r.cut_right(8.0);
                let shown = short(path);
                ui.text(&shown, r, 11.5, 400, c.faint);
                let sp = ui.spot(r, &shown, 6.0, Act::Url(path.clone()));
                sp.tip = Some(path.clone());
            }
            if grp.folders.len() > FOLDERS_SHOWN {
                let left = (grp.folders.len() - FOLDERS_SHOWN) as u64;
                ui.text(&tr("and {} more").replace("{}", &left.to_string()), list.cut_top(FOLDER), 11.5, 400, c.faint);
            }
        }
    }
}
