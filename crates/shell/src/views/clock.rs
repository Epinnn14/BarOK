//! A clock face for the time of a sticky note: the hour first, on two rings like a 24-hour watch, then the minutes.
use crate::state::*;
use crate::ui::*;
use barok_core::date::{minutes, Date};
use barok_core::i18n::{month, tr, weekday_short};
use barok_core::rect;

pub const SIZE: (f32, f32) = (284.0, 372.0);
const DIAL: f32 = 220.0;
const OUTER: f32 = 86.0;
const INNER: f32 = 56.0;
const DOT: f32 = 16.0;

/// One number on the face: its words, where it is, whether it is the one chosen, what it does, and whether it is on the outer ring.
struct Mark {
    label: String,
    at: (f32, f32),
    on: bool,
    act: Act,
    big: bool,
}

/// The time already chosen for this note on this day, or the next full hour.
fn chosen(st: &State, note: usize, day: Date) -> i64 {
    st.stickies.get(note).filter(|s| s.day == Some(day)).and_then(|s| s.minutes).unwrap_or((minutes(st.now) / 60 + 1) % 24 * 60)
}

pub fn draw(ui: &mut Ui, note: usize, day: Date, hour: Option<u8>) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(16.0, 16.0);
    let now = chosen(st, note, day);
    let (h, m) = (hour.map_or(now / 60, |h| h as i64), if hour.is_some() { now % 60 / 5 * 5 } else { now % 60 });
    let name = format!("{} {} {}", weekday_short(day.weekday()).trim_end_matches('.'), day.d, month(day.m).chars().take(3).collect::<String>());
    ui.text(&name, a.cut_top(18.0), 12.5, 400, c.dim);
    a.cut_top(4.0);

    // The time so far: the part being chosen is lit, the hour takes you back to the hours.
    let row = a.cut_top(44.0);
    let colon = ui.p.measure(":", 28.0, 600) + 12.0;
    let part = 64.0;
    let x = row.cx() - part - colon / 2.0;
    let hr = rect(x, row.y, part, row.h);
    let mr = rect(x + part + colon, row.y, part, row.h);
    ui.p.fill(hr, 12.0, if hour.is_none() { c.accent.alpha(0.22) } else { c.track });
    ui.p.fill(mr, 12.0, if hour.is_some() { c.accent.alpha(0.22) } else { c.track });
    ui.center(&format!("{h:02}"), hr, 28.0, 600, if hour.is_none() { c.accent } else { c.text });
    ui.center(":", rect(hr.right(), row.y, colon, row.h), 28.0, 600, c.dim);
    ui.center(&format!("{m:02}"), mr, 28.0, 600, if hour.is_some() { c.accent } else { c.dim });
    if hour.is_some() {
        ui.spot(hr, tr("Hour"), 12.0, Act::Clock(note, day, None));
    }
    a.cut_top(10.0);

    // The face, with the hand on the value chosen.
    let face = a.cut_top(DIAL);
    let (cx, cy) = (face.cx(), face.cy());
    ui.p.circle(cx, cy, DIAL / 2.0, c.well);
    let at = |i: usize, r: f32| {
        let t = i as f32 / 12.0 * std::f32::consts::TAU;
        (cx + r * t.sin(), cy - r * t.cos())
    };
    let mut marks: Vec<Mark> = vec![];
    match hour {
        None => {
            for i in 0..12 {
                let outer = if i == 0 { 12 } else { i as i64 };
                let inner = if i == 0 { 0 } else { i as i64 + 12 };
                for (v, r, big) in [(outer, OUTER, true), (inner, INNER, false)] {
                    marks.push(Mark { label: format!("{v:02}"), at: at(i, r), on: v == h, act: Act::Clock(note, day, Some(v as u8)), big });
                }
            }
        }
        Some(hh) => {
            for i in 0..12 {
                let v = i as i64 * 5;
                marks.push(Mark { label: format!("{v:02}"), at: at(i, OUTER), on: v == m, act: Act::ClockSet(note, day, Some(hh as i64 * 60 + v)), big: true });
            }
        }
    }
    if let Some(p) = marks.iter().find(|x| x.on).map(|x| x.at) {
        ui.p.line((cx, cy), p, 2.0, c.accent);
        ui.p.circle(p.0, p.1, DOT, c.accent);
    }
    ui.p.circle(cx, cy, 4.0, c.accent);
    for Mark { label, at: (x, y), on, act, big } in marks {
        let r = rect(x - DOT, y - DOT, DOT * 2.0, DOT * 2.0);
        let col = if on {
            c.on_accent
        } else if big {
            c.text
        } else {
            c.dim
        };
        ui.center(&label, r, if big { 13.5 } else { 11.5 }, if big { 600 } else { 400 }, col);
        let s = ui.spot(r, &label, DOT, act);
        s.glow = None;
        s.role = Role::Radio(on);
    }
    a.cut_top(10.0);

    let mut foot = a.cut_top(32.0);
    let w = ui.p.measure(tr("No time"), 13.0, 600) + 28.0;
    ui.button(foot.cut_left(w), None, tr("No time"), Kind::Quiet, Act::ClockSet(note, day, None));
    let hint = if hour.is_none() { tr("Choose the hour") } else { tr("Choose the minutes") };
    ui.right(hint, foot, 12.0, 400, c.faint);
}
