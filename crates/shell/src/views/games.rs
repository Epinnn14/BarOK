//! Steam games: the covers of the installed ones, which scroll, and the ones played last along the bottom. A click starts a
//! game; one that is not installed opens in Steam, where it can be. After the Steam panel of Smooth 0.7 (GPL-3.0).
use crate::state::*;
use crate::ui::*;
use barok_core::i18n::tr;
use barok_core::{rect, Rect};
use barok_platform::steam::Game;
use std::path::PathBuf;

const PAD: f32 = 16.0;
const GAP: f32 = 9.0;
/// The shapes of Steam's covers.
const TALL: (f32, f32) = (88.0, 132.0);
const WIDE_H: f32 = 41.0;
const HEAD: f32 = 40.0;
const LABEL: f32 = 30.0;
const ROW: f32 = TALL.1 + GAP;
/// More rows than this scroll.
const ROWS: usize = 2;
/// Loads a cover from a file, as large as it is shown.
pub const COVER: &str = "game:";

fn columns(st: &State) -> usize {
    st.games.as_ref().map_or(5, |g| g.len()).clamp(3, 5)
}
fn recent(st: &State) -> Vec<&Game> {
    let mut all: Vec<&Game> = st.games.iter().flatten().filter(|g| g.played > 0).collect();
    all.sort_by_key(|g| std::cmp::Reverse(g.played));
    all.truncate(columns(st));
    all
}
fn rows(st: &State) -> usize {
    st.games.as_ref().map_or(0, |g| g.len()).div_ceil(columns(st))
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let n = columns(st) as f32;
    let games = if rows(st) == 0 { 150.0 } else { rows(st).min(ROWS) as f32 * ROW - GAP };
    let last = if recent(st).is_empty() { 0.0 } else { LABEL + WIDE_H };
    (n * TALL.0 + (n - 1.0) * GAP + PAD * 2.0, (PAD * 2.0 + HEAD + games + last).min(ctx.h - 90.0))
}

fn cover(ui: &mut Ui, r: Rect, g: &Game, p: &Option<PathBuf>) {
    let c = ui.c;
    let there = p.as_ref().filter(|_| ui.p.sees(r)).and_then(|p| ui.st.icon(&format!("{COVER}{}", p.to_string_lossy())));
    match there {
        // What is not installed is a little paler.
        Some(b) => ui.p.image(&b, r, 9.0, if g.installed { 1.0 } else { 0.55 }),
        None => {
            ui.p.fill(r, 9.0, c.track);
            // Without a cover the name has to do.
            if p.is_none() {
                ui.para(&g.name, r.inset(8.0, 8.0), 11.5, c.dim);
            }
        }
    }
    if !g.installed {
        let q = rect(r.right() - 25.0, r.bottom() - 25.0, 19.0, 19.0);
        ui.p.circle(q.cx(), q.cy(), 9.5, barok_core::color::Color::BLACK.alpha(0.6));
        ui.p.icon(g::DOWNLOAD, q, 10.0, barok_core::color::Color::WHITE);
    }
    let name = if g.name.is_empty() { tr("Steam game") } else { &g.name };
    let (label, act) = if g.installed {
        (name.to_string(), Act::Url(format!("steam://rungameid/{}", g.id)))
    } else {
        (format!("{name}, {}", tr("not installed")), Act::Url(format!("steam://nav/games/details/{}", g.id)))
    };
    let s = ui.spot(r, &label, 9.0, act);
    s.tip = Some(label);
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut h = a.cut_top(HEAD);
    h.cut_bottom(10.0);
    let open = tr("Open Steam");
    let w = ui.p.measure(open, 12.5, 600) + 28.0;
    ui.button(h.cut_right(w), None, open, Kind::Normal, Act::Url("steam://open/main".into()));
    h.cut_right(8.0);
    let big = tr("Big Picture");
    let w = ui.p.measure(big, 12.5, 600) + 28.0;
    ui.button(h.cut_right(w), None, big, Kind::Quiet, Act::Url("steam://open/bigpicture".into()));
    ui.p.icon(g::GAME, h.cut_left(22.0), 16.0, c.text);
    h.cut_left(6.0);
    ui.text(tr("Games"), h, 15.0, 600, c.text);

    let last = recent(st);
    if !last.is_empty() {
        let mut low = a.cut_bottom(LABEL + WIDE_H);
        ui.text(tr("Played lately"), low.cut_top(LABEL), 12.5, 600, c.dim);
        for (n, g) in last.iter().enumerate() {
            cover(ui, rect(low.x + n as f32 * (TALL.0 + GAP), low.y, TALL.0, WIDE_H), g, &g.wide);
        }
    }
    match &st.games {
        None => ui.center(tr("Looking for your games"), a, 12.5, 400, c.dim),
        Some(all) if all.is_empty() => ui.empty(a, g::GAME, tr("No Steam games here"), tr("Games you install with Steam show up here")),
        Some(_) => ui.out.body = Some((a, rows(st) as f32 * ROW - GAP)),
    }
}

/// The covers, which scroll when there are many.
pub fn body(ui: &mut Ui) {
    let st = ui.st;
    let a = ui.p.area();
    let n = columns(st);
    for (k, g) in st.games.iter().flatten().enumerate() {
        let r = rect(a.x + (k % n) as f32 * (TALL.0 + GAP), a.y + (k / n) as f32 * ROW, TALL.0, TALL.1);
        cover(ui, r, g, &g.tall);
    }
}
