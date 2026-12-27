//! Titles of songs as people would write them. Players that play from video sites pass on the
//! video's title: "Artist - Song (Official Video)", by a channel whose name is not the artist's.

/// Words in brackets that say what the video is, not what the song is called.
const NOISE: [&str; 13] = ["official", "video", "audio", "lyric", "lyrics", "visualizer", "visualiser", "mv", "m/v", "hd", "4k", "hq", "clip"];
/// After " - ", these mean a version of the song, not its title.
const VERSION: [&str; 12] = ["remix", "remaster", "remastered", "live", "edit", "version", "mix", "acoustic", "extended", "slowed", "sped", "radio"];

fn noise(inner: &str) -> bool {
    let inner = inner.to_lowercase();
    inner.split(|c: char| !c.is_alphanumeric() && c != '/').any(|w| NOISE.contains(&w))
}

/// The title without the brackets that only describe the video.
fn strip(title: &str) -> String {
    let title = title.split(" | ").next().unwrap_or(title);
    let mut out = String::new();
    let mut rest = title;
    while let Some(open) = rest.find(['(', '[']) {
        let close = if rest[open..].starts_with('(') { ')' } else { ']' };
        let Some(len) = rest[open..].find(close) else { break };
        out.push_str(&rest[..open]);
        if !noise(&rest[open + 1..open + len]) {
            out.push_str(&rest[open..=open + len]);
        }
        rest = &rest[open + len + 1..];
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Artist and title, tidied. An "Artist - Song" title names the artist better than the channel does.
pub fn tidy(artist: &str, title: &str) -> (String, String) {
    let artist = artist.trim().trim_end_matches(" - Topic").trim().to_string();
    let title = strip(title);
    if let Some((left, right)) = title.split_once(" - ") {
        let (left, right) = (left.trim(), right.trim());
        let version = right.split(|c: char| !c.is_alphanumeric()).next().is_some_and(|w| VERSION.contains(&w.to_lowercase().as_str()));
        if !left.is_empty() && !right.is_empty() && !version {
            return (left.to_string(), right.to_string());
        }
    }
    if title.is_empty() {
        return (artist, String::new());
    }
    (artist, title)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(a: &str, s: &str) -> (String, String) {
        tidy(a, s)
    }
    #[test]
    fn video_titles_become_song_titles() {
        assert_eq!(t("Chambers of Secrets", "Trevor Jackson - What It Is (Block Boy)"), ("Trevor Jackson".into(), "What It Is (Block Boy)".into()));
        assert_eq!(t("Vedo", "Vedo - Fine Shyt (Official Audio)"), ("Vedo".into(), "Fine Shyt".into()));
        assert_eq!(t("J.Tajor", "Like I Do (Official Music Video)"), ("J.Tajor".into(), "Like I Do".into()));
        assert_eq!(t("The Weeknd", "Reminder (Official Video)"), ("The Weeknd".into(), "Reminder".into()));
        assert_eq!(t("Breezy Kinetic Audio", "Chris Brown - You Know That [Lyric Video]"), ("Chris Brown".into(), "You Know That".into()));
        assert_eq!(t("Doechii", "What It Is (Block Boy) feat. Kodak Black"), ("Doechii".into(), "What It Is (Block Boy) feat. Kodak Black".into()));
        assert_eq!(t("Khalid - Topic", "Better"), ("Khalid".into(), "Better".into()));
        assert_eq!(t("Someone", "Song | Official Video"), ("Someone".into(), "Song".into()));
    }
    #[test]
    fn versions_and_odd_titles_stay() {
        assert_eq!(t("Queen", "Bohemian Rhapsody - Remastered 2011"), ("Queen".into(), "Bohemian Rhapsody - Remastered 2011".into()));
        assert_eq!(t("X", "Song (Live)"), ("X".into(), "Song (Live)".into()));
        assert_eq!(t("X", "Lagu (MV)"), ("X".into(), "Lagu".into()));
        assert_eq!(t("X", "- Odd"), ("X".into(), "- Odd".into()));
        assert_eq!(t("X", "(Official Video)"), ("X".into(), String::new()));
    }
}
