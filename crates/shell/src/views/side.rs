//! The sidebar at the right edge, after Samsung's edge panel: buttons for apps, folders, websites and what BarOK does,
//! and what can be added to them.
use crate::state::*;
use crate::ui::*;
use barok_core::config::REPOS;
use barok_core::i18n::tr;
use barok_core::shortcuts::{action_name, folder_name, web_name, Kind as Of, Shortcut, ACTIONS};
use barok_core::{rect, Rect};

const PAD: f32 = 14.0;
const COLS: usize = 2;
const TILE_W: f32 = 76.0;
const TILE_H: f32 = 80.0;
const GAP: f32 = 6.0;
const FOOT: f32 = 34.0;
const ADD_W: f32 = 300.0;
const ROW: f32 = 40.0;
const ROWS: usize = 8;
pub const HANDLE: (f32, f32) = (12.0, 76.0);

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if st.side_tab.is_some() {
        return (ADD_W, (PAD * 2.0 + 32.0 + 8.0 + 34.0 + 10.0 + ROWS as f32 * ROW).min(ctx.h - 16.0));
    }
    let n = st.cfg.side.items.len() + 1;
    let rows = n.div_ceil(COLS) as f32;
    (PAD * 2.0 + COLS as f32 * TILE_W + GAP, (PAD * 2.0 + rows * (TILE_H + GAP) - GAP + FOOT).min(ctx.h - 16.0))
}

/// A folder as Windows knows it: `~` is the user's folder.
pub fn place(target: &str) -> String {
    match target.strip_prefix('~') {
        Some(rest) => std::env::var("USERPROFILE").unwrap_or_default() + rest,
        None => target.to_string(),
    }
}

pub fn action_glyph(id: &str) -> char {
    match id {
        "sweep" => g::DISK,
        "screenshot" => g::CAMERA,
        "clipboard" => g::PASTE,
        "home" => g::HOME,
        "settings" => g::SETTINGS,
        "desktop" => g::SCREEN,
        "taskmgr" => g::CPU,
        "lock" => g::LOCK,
        "mic" => g::MIC,
        "games" => g::GAME,
        _ => g::BOLT,
    }
}

/// What a button is called under its icon.
pub fn name(st: &State, s: &Shortcut) -> String {
    if !s.name.is_empty() {
        return s.name.clone();
    }
    match s.kind {
        Of::App => st.app_name(&s.target),
        Of::Folder => folder_name(&s.target),
        Of::Web => web_name(&s.target),
        Of::Action => tr(action_name(&s.target)).to_string(),
    }
}

/// The icon of a button.
pub fn icon(ui: &mut Ui, s: &Shortcut, label: &str, r: Rect) {
    let c = ui.c;
    match s.kind {
        Of::App => ui.picture(&IconRef::App(s.target.clone()), r),
        Of::Folder => ui.picture(&IconRef::File(place(&s.target)), r),
        Of::Web => {
            letter(ui.p, &c, label, r);
            let b = rect(r.right() - 13.0, r.bottom() - 13.0, 15.0, 15.0);
            ui.p.fill(b, 7.5, c.raised);
            ui.p.icon(g::GLOBE, b, 9.0, c.dim);
        }
        Of::Action => {
            ui.p.fill(r, r.h * 0.3, c.accent.alpha(0.16));
            ui.p.icon(action_glyph(&s.target), r, r.h * 0.44, c.accent);
        }
    }
}

pub fn handle(ui: &mut Ui) {
    let a = ui.p.area();
    ui.p.fill(rect(a.cx() - 1.5, 16.0, 3.0, a.h - 32.0), 1.5, ui.c.dim);
    let s = ui.spot(a, tr("Sidebar"), a.w / 2.0, Act::SideTab(None));
    s.glow = None;
}

pub fn draw(ui: &mut Ui) {
    match ui.st.side_tab {
        Some(of) => adding(ui, of),
        None => buttons(ui),
    }
}

fn buttons(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let foot = a.cut_bottom(FOOT).cut_bottom(28.0);
    let items = &st.cfg.side.items;
    for k in 0..=items.len() {
        let r = rect(a.x + (k % COLS) as f32 * (TILE_W + GAP), a.y + (k / COLS) as f32 * (TILE_H + GAP), TILE_W, TILE_H);
        if r.bottom() > a.bottom() + 1.0 {
            break;
        }
        let pic = rect(r.cx() - 20.0, r.y + 10.0, 40.0, 40.0);
        let words = rect(r.x + 2.0, r.y + 55.0, r.w - 4.0, 18.0);
        match items.get(k) {
            Some(s) => {
                let label = name(st, s);
                icon(ui, s, &label, pic);
                ui.center(&label, words, 11.5, 400, c.text);
                let sp = ui.spot(r, &label, 14.0, Act::Shortcut(s.clone()));
                sp.alt = Act::Open(What::Menu(Menu::Side(k)));
                sp.tip = Some(label.clone());
            }
            None => {
                ui.p.stroke(pic.inset(0.75, 0.75), 12.0, 1.5, c.faint);
                ui.p.icon(g::ADD, pic, 16.0, c.dim);
                ui.center(tr("Add"), words, 11.5, 400, c.dim);
                ui.spot(r, tr("Add"), 14.0, Act::SideTab(Some(Of::App)));
            }
        }
    }
    let s = ui.button(foot, Some(g::SETTINGS), tr("Edit"), Kind::Quiet, Act::Open(What::Settings(Page::Side)));
    s.detail = tr("Sidebar").into();
}

/// Folders most people want at hand, by the name kept in the settings.
pub fn usual_folders() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = [("Desktop", "Desktop"), ("Documents", "Documents"), ("Downloads", "Downloads"), ("Pictures", "Pictures"), ("Music", "Music"), ("Videos", "Videos")]
        .into_iter()
        .map(|(name, dir)| (format!(r"~\{dir}"), tr(name).to_string()))
        .collect();
    v.push((REPOS.to_string(), folder_name(REPOS)));
    v
}
/// Websites to start from.
const SITES: [(&str, &str); 4] = [("https://www.youtube.com", "YouTube"), ("https://mail.google.com", "Gmail"), ("https://drive.google.com", "Drive"), ("https://web.whatsapp.com", "WhatsApp")];

fn adding(ui: &mut Ui, of: Of) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut h = a.cut_top(32.0);
    ui.icon_button(h.cut_left(32.0).center(30.0, 30.0), g::BACK, tr("Back"), Act::SideTab(None));
    h.cut_left(8.0);
    ui.text(tr("Add to the sidebar"), h, 14.0, 600, c.text);
    a.cut_top(8.0);
    let tabs = [(tr("Apps"), Of::App), (tr("Folders"), Of::Folder), (tr("Websites"), Of::Web), (tr("Actions"), Of::Action)];
    ui.segments(a.cut_top(34.0), &tabs.map(|(l, k)| (l.to_string(), k == of, Act::SideTab(Some(k)))));
    a.cut_top(10.0);
    let have = |s: &Shortcut| st.cfg.side.items.iter().any(|x| x.same(s));
    let mut rows: Vec<Shortcut> = vec![];
    match of {
        Of::App => {
            ui.field(a.cut_top(34.0).inset(0.0, 1.0), Field::SideApp, tr("Search apps"), Some(g::SEARCH), 13.0);
            a.cut_top(6.0);
            let q = st.draft(Field::SideApp).trim().to_lowercase();
            let mut apps: Vec<_> = st.apps.iter().filter(|x| q.is_empty() || x.name.to_lowercase().contains(&q)).collect();
            apps.sort_by_key(|x| (!x.name.to_lowercase().starts_with(&q), x.name.to_lowercase()));
            rows = apps.into_iter().map(|x| Shortcut::new(Of::App, x.id.clone(), "")).filter(|s| !have(s)).take(ROWS - 1).collect();
        }
        Of::Folder => {
            let pick = a.cut_bottom(34.0);
            a.cut_bottom(6.0);
            ui.button(pick, Some(g::FOLDER), tr("Choose a folder…"), Kind::Normal, Act::SideFolder);
            rows = usual_folders().into_iter().map(|(t, n)| Shortcut::new(Of::Folder, t, n)).filter(|s| !have(s)).collect();
        }
        Of::Web => {
            ui.field(a.cut_top(34.0).inset(0.0, 1.0), Field::SideWeb, tr("Type an address, then Enter"), Some(g::GLOBE), 13.0);
            a.cut_top(6.0);
            rows = SITES.iter().map(|(u, n)| Shortcut::new(Of::Web, *u, *n)).filter(|s| !have(s)).collect();
        }
        Of::Action => rows = ACTIONS.iter().map(|id| Shortcut::new(Of::Action, *id, "")).filter(|s| !have(s)).collect(),
    }
    if rows.is_empty() {
        ui.center(tr("Everything here is in the sidebar"), a.cut_top(ROW), 12.0, 400, c.faint);
    }
    for s in rows {
        if a.h < ROW {
            break;
        }
        let r = a.cut_top(ROW);
        let label = name(st, &s);
        let mut q = r.inset(4.0, 0.0);
        ui.p.icon(g::ADD, q.cut_right(24.0), 12.0, c.dim);
        icon(ui, &s, &label, q.cut_left(28.0).center(26.0, 26.0));
        q.cut_left(10.0);
        ui.text(&label, q, 13.0, 400, c.text);
        let sp = ui.spot(r, &label, 10.0, Act::SideAdd(s.clone()));
        sp.detail = tr("Add to the sidebar").into();
    }
}
