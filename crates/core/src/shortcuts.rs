//! The sidebar at the edge of the screen: apps, folders, websites and things BarOK does, one click away.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    App,
    Folder,
    Web,
    Action,
}

/// One button of the sidebar.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shortcut {
    pub kind: Kind,
    /// The id of an app, a folder (`~` is the user's folder), an https address, or one of [`ACTIONS`].
    pub target: String,
    /// What it is called under its icon; empty means a name of its own.
    #[serde(default)]
    pub name: String,
}

impl Shortcut {
    pub fn new(kind: Kind, target: impl Into<String>, name: impl Into<String>) -> Self {
        Shortcut { kind, target: target.into(), name: name.into() }
    }
    /// The same button, whatever it is called.
    pub fn same(&self, o: &Shortcut) -> bool {
        self.kind == o.kind && self.target.eq_ignore_ascii_case(&o.target)
    }
}

/// What BarOK itself can do from the sidebar, by the name kept in the settings.
pub const ACTIONS: [&str; 10] = ["sweep", "screenshot", "clipboard", "home", "settings", "desktop", "taskmgr", "lock", "mic", "games"];

/// What an action is called.
pub fn action_name(id: &str) -> &'static str {
    match id {
        "sweep" => "Sweep",
        "screenshot" => "Screenshot",
        "clipboard" => "Clipboard",
        "home" => "Home",
        "settings" => "Settings",
        "desktop" => "Show desktop",
        "taskmgr" => "Task Manager",
        "lock" => "Lock",
        "mic" => "Microphones",
        "games" => "Games",
        _ => "",
    }
}

/// An address someone typed, as one the browser can open; `None` if it is not one.
pub fn web_address(typed: &str) -> Option<String> {
    let t = typed.trim();
    if t.is_empty() || t.contains(char::is_whitespace) || t.starts_with("http://") {
        return None;
    }
    let url = if t.starts_with("https://") { t.to_string() } else { format!("https://{t}") };
    let host = host(&url);
    (host.contains('.') && !host.starts_with('.') && !host.ends_with('.')).then_some(url)
}

fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |x| x.1);
    rest.split(['/', '?', '#', ':']).next().unwrap_or_default()
}

/// A short name for a website: `https://www.github.com/x` is `Github`.
pub fn web_name(url: &str) -> String {
    let h = host(url).trim_start_matches("www.").trim_start_matches("m.");
    let parts: Vec<&str> = h.split('.').collect();
    // The part before the end, unless that is a second-level end such as co.id.
    let pick = match parts.len() {
        0 | 1 => h,
        n if n >= 3 && matches!(parts[n - 2], "co" | "com" | "ac" | "go" | "or" | "net" | "org") => parts[n - 3],
        n => parts[n - 2],
    };
    let mut c = pick.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// The last part of a folder's path.
pub fn folder_name(path: &str) -> String {
    let p = path.trim_end_matches(['\\', '/']);
    match p.rsplit(['\\', '/']).next() {
        Some(n) if !n.is_empty() && !n.ends_with(':') => n.to_string(),
        _ => p.to_string(),
    }
}

/// Moves the button at `from` by `by` places, staying in the list.
pub fn shift(list: &mut [Shortcut], from: usize, by: isize) {
    if from >= list.len() {
        return;
    }
    let to = (from as isize + by).clamp(0, list.len() as isize - 1) as usize;
    if to < from {
        list[to..=from].rotate_right(1);
    } else {
        list[from..=to].rotate_left(1);
    }
}

/// The keys that open the sidebar at first.
pub const KEY: &str = "Win+Alt+S";

/// A key with the modifiers held with it, as the keyboard hook compares it: the virtual key in the low 16 bits, then Win,
/// Ctrl, Alt and Shift. 0 is no key at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord(pub u32);

impl Chord {
    pub const WIN: u32 = 1 << 16;
    pub const CTRL: u32 = 1 << 17;
    pub const ALT: u32 = 1 << 18;
    pub const SHIFT: u32 = 1 << 19;

    /// `Win+Alt+S`, `ctrl + shift + f2`… At least Win, Ctrl or Alt, and one letter, digit or F-key; empty is none.
    pub fn parse(s: &str) -> Option<Chord> {
        let mut bits = 0u32;
        let mut key = None;
        for part in s.split('+').map(|p| p.trim().to_ascii_lowercase()) {
            let bit = match part.as_str() {
                "win" | "windows" | "super" => Chord::WIN,
                "ctrl" | "control" => Chord::CTRL,
                "alt" => Chord::ALT,
                "shift" => Chord::SHIFT,
                _ => 0,
            };
            if bit != 0 {
                bits |= bit;
                continue;
            }
            if key.is_some() {
                return None;
            }
            let b = part.as_bytes();
            key = Some(match b {
                [c @ b'a'..=b'z'] => (c - b'a' + b'A') as u32,
                [c @ b'0'..=b'9'] => *c as u32,
                [b'f', ..] => match part[1..].parse::<u32>() {
                    Ok(n @ 1..=24) => 0x6F + n,
                    _ => return None,
                },
                _ => return None,
            });
        }
        let key = key?;
        (bits & (Chord::WIN | Chord::CTRL | Chord::ALT) != 0).then_some(Chord(bits | key))
    }
    pub fn key(self) -> u16 {
        (self.0 & 0xffff) as u16
    }
    pub fn has(self, bit: u32) -> bool {
        self.0 & bit != 0
    }
    /// The way people write it: `Win+Ctrl+Alt+Shift+S`.
    pub fn name(self) -> String {
        let mut parts: Vec<String> =
            [(Chord::WIN, "Win"), (Chord::CTRL, "Ctrl"), (Chord::ALT, "Alt"), (Chord::SHIFT, "Shift")].iter().filter(|(b, _)| self.has(*b)).map(|(_, n)| n.to_string()).collect();
        let k = self.key() as u32;
        parts.push(match k {
            0x70..=0x87 => format!("F{}", k - 0x6F),
            _ => char::from_u32(k).map(String::from).unwrap_or_default(),
        });
        parts.join("+")
    }
}

/// What a new sidebar holds.
/// The buttons a new sidebar starts with; `repos`, a folder of code, brings it and GitHub along.
pub fn first(repos: &str) -> Vec<Shortcut> {
    let mut v = vec![Shortcut::new(Kind::Folder, r"~\Downloads", "Downloads")];
    if repos.is_empty() {
        v.push(Shortcut::new(Kind::Folder, r"~\Documents", "Documents"));
        v.push(Shortcut::new(Kind::Folder, r"~\Pictures", "Pictures"));
    } else {
        v.push(Shortcut::new(Kind::Folder, repos, folder_name(repos)));
        v.push(Shortcut::new(Kind::Web, "https://github.com", "GitHub"));
    }
    v.extend(["sweep", "screenshot", "settings"].map(|a| Shortcut::new(Kind::Action, a, "")));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_addresses() {
        assert_eq!(web_address("github.com").as_deref(), Some("https://github.com"));
        assert_eq!(web_address(" https://youtube.com/feed ").as_deref(), Some("https://youtube.com/feed"));
        assert_eq!(web_address("http://example.com"), None);
        assert_eq!(web_address("hello"), None);
        assert_eq!(web_address("two words.com"), None);
        assert_eq!(web_address(""), None);
    }

    #[test]
    fn names_of_websites_and_folders() {
        assert_eq!(web_name("https://www.github.com/Epinnn14"), "Github");
        assert_eq!(web_name("https://mail.google.com"), "Google");
        assert_eq!(web_name("https://www.tokopedia.co.id/x"), "Tokopedia");
        assert_eq!(web_name("https://localhost:3000"), "Localhost");
        assert_eq!(folder_name(r"C:\Belajar\Github Random\"), "Github Random");
        assert_eq!(folder_name(r"~\Downloads"), "Downloads");
        assert_eq!(folder_name(r"D:\"), "D:");
        assert_eq!(action_name("sweep"), "Sweep");
        assert!(ACTIONS.iter().all(|a| !action_name(a).is_empty()));
    }

    #[test]
    fn keys_people_type() {
        let c = Chord::parse(KEY).unwrap();
        assert_eq!(c, Chord(Chord::WIN | Chord::ALT | 0x53));
        assert_eq!(c.name(), "Win+Alt+S");
        assert_eq!(Chord::parse(" ctrl + shift + f2 ").map(|c| c.name()).as_deref(), Some("Ctrl+Shift+F2"));
        assert_eq!(Chord::parse("Alt+1").map(|c| c.key()), Some(0x31));
        // Shift alone, two keys, unknown keys and nothing at all are not shortcuts.
        for bad in ["Shift+S", "S", "Win+S+D", "Win+Space", "Win+F25", "Ctrl+Alt", ""] {
            assert_eq!(Chord::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn moving_stays_in_the_list() {
        let s = |n: &str| Shortcut::new(Kind::App, n, "");
        let mut v = vec![s("a"), s("b"), s("c"), s("d")];
        shift(&mut v, 3, -2);
        assert_eq!(v.iter().map(|x| x.target.as_str()).collect::<String>(), "adbc");
        shift(&mut v, 0, 10);
        assert_eq!(v.iter().map(|x| x.target.as_str()).collect::<String>(), "dbca");
        shift(&mut v, 9, 1);
        assert_eq!(v.len(), 4);
        assert!(Shortcut::new(Kind::Web, "https://GitHub.com", "x").same(&Shortcut::new(Kind::Web, "https://github.com", "")));
    }
}
