//! The card at the top right of the main screen when an event starts soon.
use crate::state::*;
use crate::ui::*;
use barok_core::date::{clock, minutes};
use barok_core::i18n::tr;
use barok_core::rect;

pub const SIZE: (f32, f32) = (330.0, 112.0);

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let Some(r) = &st.reminder else { return };
    let mut a = ui.p.area().inset(16.0, 14.0);
    let mut keys = a.cut_bottom(32.0);
    a.cut_bottom(8.0);
    let tile = a.cut_left(36.0).cut_top(36.0);
    ui.p.fill(tile, 11.0, c.accent.alpha(0.18));
    ui.p.icon(g::BELL, tile, 15.0, c.accent);
    a.cut_left(12.0);
    let left = barok_core::remind::minutes_left(r.start, st.now);
    let when = if left == 0 { tr("Now").to_string() } else { tr("In {} min").replace("{}", &left.to_string()) };
    let line = format!("{when} · {}", clock(minutes(r.start), st.h24()));
    ui.text(&line, rect(a.x, a.y, a.w, 16.0), 12.0, 400, c.dim);
    ui.text(&r.title, rect(a.x, a.y + 17.0, a.w, 21.0), 14.5, 600, c.text);
    let s = ui.spot(rect(tile.x, tile.y, a.right() - tile.x, 40.0), &r.title, 10.0, Act::Open(What::Home));
    s.detail = line.clone();
    let done_w = ui.p.measure(tr("Dismiss"), 13.0, 600) + 32.0;
    ui.button(keys.cut_right(done_w), None, tr("Dismiss"), Kind::Primary, Act::Remind(false));
    keys.cut_right(8.0);
    let later_w = ui.p.measure(tr("In 5 minutes"), 13.0, 600) + 32.0;
    ui.button(keys.cut_right(later_w), None, tr("In 5 minutes"), Kind::Normal, Act::Remind(true));
}
