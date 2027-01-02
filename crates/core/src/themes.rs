//! Looks to start from: one click sets the colour, the glass, the light or dark and the way things move. Everything stays
//! adjustable on its own afterwards.
use crate::config::{Config, Finish, Glass, MotionSpeed, MotionStyle, Outline, Shape, Spacing, Theme};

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
    pub finish: Finish,
}

#[allow(clippy::too_many_arguments)]
const fn preset(name: &'static str, finish: Finish, accent: &'static str, theme: Theme, glass: Glass, tint: f32, style: MotionStyle, speed: MotionSpeed, magnify: bool) -> Preset {
    Preset { name, accent, theme, glass, tint, style, speed, magnify, finish }
}

use Finish::*;
use Glass::*;
use MotionSpeed::*;
use MotionStyle::*;
use Theme::*;
pub const PRESETS: [Preset; 8] = [
    preset("Classic", Clear, "", Auto, Live, 0.62, Springy, Normal, true),
    preset("Glossy", Glossy, "#3f87e0", Dark, Live, 0.6, Springy, Normal, true),
    preset("Frosted", Clear, "#7aa2f7", Light, Live, 0.35, Calm, Normal, true),
    preset("Aurora", Aurora, "#a78bfa", Dark, Live, 0.66, Springy, Normal, true),
    preset("Sunset", Glossy, "#ff8a4c", Dark, Live, 0.6, Springy, Normal, true),
    preset("Forest", Matte, "#4caf7a", Dark, Live, 0.7, Calm, Relaxed, false),
    preset("Neon", Clear, "#00e5ff", Dark, Live, 0.85, Springy, Snappy, true),
    preset("Minimal", Matte, "#9aa0a6", Dark, Solid, 0.9, Calm, Snappy, false),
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
        c.look.finish = self.finish;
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
            && l.finish == self.finish
    }
}

/// Shapes for the bar: the corners of the islands, the room between them and the line around them.
pub struct BarStyle {
    pub name: &'static str,
    pub shape: Shape,
    pub spacing: Spacing,
    pub outline: Outline,
}
pub const BAR_STYLES: [BarStyle; 5] = [
    BarStyle { name: "Glass", shape: Shape::Round, spacing: Spacing::Apart, outline: Outline::Soft },
    BarStyle { name: "Cozy", shape: Shape::Soft, spacing: Spacing::Apart, outline: Outline::Soft },
    BarStyle { name: "Dock", shape: Shape::Soft, spacing: Spacing::Joined, outline: Outline::Soft },
    BarStyle { name: "Outline", shape: Shape::Round, spacing: Spacing::Apart, outline: Outline::Accent },
    BarStyle { name: "Flat", shape: Shape::Square, spacing: Spacing::Close, outline: Outline::None },
];
impl BarStyle {
    pub fn apply(&self, c: &mut Config) {
        (c.bar.shape, c.bar.spacing, c.bar.outline) = (self.shape, self.spacing, self.outline);
    }
    pub fn on(&self, c: &Config) -> bool {
        (c.bar.shape, c.bar.spacing, c.bar.outline) == (self.shape, self.spacing, self.outline)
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
        for b in &BAR_STYLES {
            let mut c = Config::default();
            b.apply(&mut c);
            assert_eq!(BAR_STYLES.iter().filter(|x| x.on(&c)).count(), 1, "{}", b.name);
        }
        assert!(BAR_STYLES[0].on(&Config::default()), "the bar as it comes is Glass");
    }
}
