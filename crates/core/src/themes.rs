//! Looks to start from: one click sets the colour, the glass, the light or dark and the way things move. Everything stays
//! adjustable on its own afterwards.
use crate::config::{Config, Glass, MotionSpeed, MotionStyle, Theme};

pub struct Preset {
    pub name: &'static str,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: &'static str,
    pub theme: Theme,
    pub glass: Glass,
    pub tint: f32,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    /// Icons that grow under the pointer.
    pub magnify: bool,
}

#[allow(clippy::too_many_arguments)]
const fn preset(name: &'static str, accent: &'static str, theme: Theme, glass: Glass, tint: f32, style: MotionStyle, speed: MotionSpeed, magnify: bool) -> Preset {
    Preset { name, accent, theme, glass, tint, style, speed, magnify }
}

use Glass::*;
use MotionSpeed::*;
use MotionStyle::*;
use Theme::*;
pub const PRESETS: [Preset; 8] = [
    preset("Classic", "", Auto, Live, 0.62, Springy, Normal, true),
    preset("Calm", "#8fa3bf", Dark, Live, 0.72, Calm, Relaxed, false),
    preset("Ocean", "#3f87e0", Dark, Live, 0.55, Springy, Normal, true),
    preset("Sunset", "#ff8a4c", Dark, Live, 0.6, Springy, Normal, true),
    preset("Forest", "#4caf7a", Dark, Live, 0.66, Calm, Normal, true),
    preset("Pastel", "#e48db5", Light, Live, 0.5, Springy, Normal, true),
    preset("Neon", "#00e5ff", Dark, Live, 0.85, Springy, Snappy, true),
    preset("Minimal", "#9aa0a6", Dark, Solid, 0.9, Calm, Snappy, false),
];

impl Preset {
    pub fn apply(&self, c: &mut Config) {
        c.look.accent = self.accent.into();
        c.look.theme = self.theme;
        c.look.glass = self.glass;
        c.look.tint = self.tint;
        c.look.style = self.style;
        c.look.speed = self.speed;
        c.bar.magnify = self.magnify;
    }
    /// Is this the look now?
    pub fn on(&self, c: &Config) -> bool {
        let l = &c.look;
        l.accent.eq_ignore_ascii_case(self.accent)
            && l.theme == self.theme
            && l.glass == self.glass
            && (l.tint - self.tint).abs() < 0.01
            && l.style == self.style
            && l.speed == self.speed
            && c.bar.magnify == self.magnify
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_is_recognised_once_applied() {
        for p in &PRESETS {
            let mut c = Config::default();
            p.apply(&mut c);
            c.repair();
            assert!(p.on(&c), "{}", p.name);
            assert_eq!(PRESETS.iter().filter(|q| q.on(&c)).count(), 1, "{} looks like another", p.name);
            assert!(p.accent.is_empty() || crate::color::Color::parse(p.accent).is_some());
        }
    }
}
