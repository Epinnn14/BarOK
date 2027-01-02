//! A look in a few words, to send to somebody: `barok-look dark.live.62.3f87e0.glossy.springy.normal.1.round.apart.soft`.
//! Only how things look travels, nothing else of the settings.
use crate::config::Config;
use serde::{de::DeserializeOwned, Serialize};

const HEAD: &str = "barok-look";

fn word<T: Serialize>(v: &T) -> String {
    serde_json::to_value(v).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
}
fn read<T: DeserializeOwned>(w: &str) -> Option<T> {
    serde_json::from_value(serde_json::Value::String(w.into())).ok()
}

/// The look of these settings as a line of text.
pub fn code(c: &Config) -> String {
    let l = &c.look;
    let accent = match l.accent.as_str() {
        "" => "auto".to_string(),
        a => a.trim_start_matches('#').to_lowercase(),
    };
    let parts = [
        word(&l.theme),
        word(&l.glass),
        format!("{}", (l.tint * 100.0).round() as u32),
        accent,
        word(&l.finish),
        word(&l.style),
        word(&l.speed),
        (c.bar.magnify as u8).to_string(),
        word(&c.bar.shape),
        word(&c.bar.spacing),
        word(&c.bar.outline),
    ];
    format!("{HEAD} {}", parts.join("."))
}

/// Puts a look from [`code`] on these settings; `false`, and nothing changed, if the text is not one.
pub fn apply(c: &mut Config, text: &str) -> bool {
    let Some(rest) = text.trim().strip_prefix(HEAD) else { return false };
    let p: Vec<&str> = rest.trim().split('.').collect();
    let [theme, glass, tint, accent, finish, style, speed, magnify, shape, spacing, outline] = p[..] else { return false };
    let accent = match accent {
        "auto" => String::new(),
        "windows" => "windows".into(),
        hex if crate::color::Color::parse(&format!("#{hex}")).is_some() => format!("#{hex}"),
        _ => return false,
    };
    let (Some(theme), Some(glass), Ok(tint), Some(finish), Some(style), Some(speed), Some(shape), Some(spacing), Some(outline)) =
        (read(theme), read(glass), tint.parse::<u32>(), read(finish), read(style), read(speed), read(shape), read(spacing), read(outline))
    else {
        return false;
    };
    let mut n = c.clone();
    (n.look.theme, n.look.glass, n.look.tint, n.look.accent, n.look.finish, n.look.style, n.look.speed) = (theme, glass, tint as f32 / 100.0, accent, finish, style, speed);
    n.bar.magnify = magnify == "1";
    (n.bar.shape, n.bar.spacing, n.bar.outline) = (shape, spacing, outline);
    n.repair();
    *c = n;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_look_goes_there_and_back() {
        let mut a = Config::default();
        crate::themes::PRESETS[1].apply(&mut a);
        crate::themes::BAR_STYLES[2].apply(&mut a);
        let text = code(&a);
        assert!(text.starts_with("barok-look dark.live.60.3f87e0.glossy."), "{text}");
        let mut b = Config::default();
        assert!(apply(&mut b, &format!("  {text}\n")));
        assert_eq!(code(&b), text);
        assert!(crate::themes::PRESETS[1].on(&b) && crate::themes::BAR_STYLES[2].on(&b));
        assert_eq!(b.general, a.general, "only the look travels");
        for bad in ["", "barok-look", "barok-look dark.live", "hello dark.live.60.auto.clear.springy.normal.1.round.apart.soft", "barok-look dark.live.60.zzz.clear.springy.normal.1.round.apart.soft"]
        {
            let mut c = Config::default();
            assert!(!apply(&mut c, bad), "{bad}");
            assert_eq!(c, Config::default());
        }
    }
}
