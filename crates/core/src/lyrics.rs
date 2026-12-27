//! The words of a song: found on LRCLIB, and timed when the file says when each line is sung.
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub enum Lyrics {
    /// Each line with the second it starts, in order.
    Timed(Vec<(f64, String)>),
    Plain(Vec<String>),
    /// Music without words.
    Instrumental,
}

/// The title as a player gives it, without what a video site adds to it.
pub fn clean_title(title: &str) -> String {
    const NOISE: [&str; 9] = ["official", "lyric", "lyrics", "video", "audio", "visualizer", "mv", "m/v", "hd"];
    let mut out = String::new();
    let mut rest = title;
    while let Some(open) = rest.find(['(', '[']) {
        let close = if rest[open..].starts_with('(') { ')' } else { ']' };
        let Some(len) = rest[open..].find(close) else { break };
        let inner = rest[open + 1..open + len].to_lowercase();
        out.push_str(&rest[..open]);
        if !NOISE.iter().any(|n| inner.split(|c: char| !c.is_alphanumeric() && c != '/').any(|w| w == *n)) {
            out.push_str(&rest[open..=open + len]);
        }
        rest = &rest[open + len + 1..];
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Artist and title to look for. Some players put both in the title: "Artist - Title".
pub fn parts(artist: &str, title: &str) -> (String, String) {
    let title = clean_title(title);
    let artist = artist.trim().trim_end_matches(" - Topic").to_string();
    if artist.is_empty() {
        if let Some((a, t)) = title.split_once(" - ") {
            return (a.trim().to_string(), t.trim().to_string());
        }
    }
    (artist, title)
}

/// What a song is known by. It changes when another song starts.
pub fn key(artist: &str, title: &str) -> String {
    let (a, t) = parts(artist, title);
    format!("{}\u{1f}{}", a.to_lowercase(), t.to_lowercase())
}

pub fn search_url(artist: &str, title: &str) -> String {
    let (a, t) = parts(artist, title);
    let mut url = format!("https://lrclib.net/api/search?track_name={}", crate::search::encode(&t));
    if !a.is_empty() {
        url += &format!("&artist_name={}", crate::search::encode(&a));
    }
    url
}

/// The best of what a search found: timed words before plain ones, then the length nearest to the song's.
pub fn pick(json: &str, duration: f64) -> Option<Lyrics> {
    let v: Value = serde_json::from_str(json).ok()?;
    let all = v.as_array()?;
    let text = |x: &Value, k: &str| x.get(k).and_then(|s| s.as_str()).filter(|s| !s.trim().is_empty()).map(str::to_string);
    let off = |x: &Value| match (duration > 0.0, x.get("duration").and_then(|d| d.as_f64())) {
        (true, Some(d)) => (d - duration).abs(),
        _ => 0.0,
    };
    // A version much longer or shorter is another recording, with other timings.
    let near: Vec<&Value> = all.iter().filter(|x| off(x) <= 4.0).collect();
    let pool = if near.is_empty() { all.iter().collect() } else { near };
    let best = |k: &str| pool.iter().filter(|x| text(x, k).is_some()).min_by(|a, b| off(a).total_cmp(&off(b))).copied();
    if let Some(x) = best("syncedLyrics") {
        let lines = parse_lrc(&text(x, "syncedLyrics")?);
        if !lines.is_empty() {
            return Some(Lyrics::Timed(lines));
        }
    }
    if let Some(x) = best("plainLyrics") {
        return Some(Lyrics::Plain(text(x, "plainLyrics")?.lines().map(|l| l.trim().to_string()).collect()));
    }
    pool.iter().any(|x| x.get("instrumental").and_then(|i| i.as_bool()) == Some(true)).then_some(Lyrics::Instrumental)
}

/// `[01:02.50]Words` into (62.5, "Words"). A line may carry several times; tags such as `[ar:…]` are left out.
pub fn parse_lrc(text: &str) -> Vec<(f64, String)> {
    let mut out = vec![];
    for line in text.lines() {
        let mut rest = line.trim();
        let mut times = vec![];
        while let Some(body) = rest.strip_prefix('[') {
            let Some(end) = body.find(']') else { break };
            match stamp(&body[..end]) {
                Some(t) => times.push(t),
                None if times.is_empty() => break,
                None => {}
            }
            rest = &body[end + 1..];
        }
        let words = rest.trim();
        for t in times {
            out.push((t, words.to_string()));
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

fn stamp(s: &str) -> Option<f64> {
    let (m, sec) = s.split_once(':')?;
    let m: f64 = m.trim().parse().ok()?;
    let sec: f64 = sec.trim().replace(':', ".").parse().ok()?;
    (m >= 0.0 && (0.0..60.0).contains(&sec)).then_some(m * 60.0 + sec)
}

/// The line being sung at `now`, if one has started.
pub fn current(lines: &[(f64, String)], now: f64) -> Option<usize> {
    lines.iter().rposition(|l| l.0 <= now)
}

/// When the next line starts after `now`.
pub fn next_change(lines: &[(f64, String)], now: f64) -> Option<f64> {
    lines.iter().map(|l| l.0).find(|t| *t > now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_lose_what_video_sites_add() {
        assert_eq!(clean_title("Come Around Me (Official Audio)"), "Come Around Me");
        assert_eq!(clean_title("Peaches [Official Video] (feat. Daniel Caesar)"), "Peaches (feat. Daniel Caesar)");
        assert_eq!(clean_title("Song (Live)"), "Song (Live)");
        assert_eq!(clean_title("Lagu (MV)"), "Lagu");
        assert_eq!(parts("", "Justin Bieber - Come Around Me (Lyrics)"), ("Justin Bieber".into(), "Come Around Me".into()));
        assert_eq!(parts("Justin Bieber - Topic", "Come Around Me"), ("Justin Bieber".into(), "Come Around Me".into()));
        assert_eq!(key("Justin Bieber", "Come Around Me (Official Audio)"), key("justin bieber", "Come around me"));
    }

    #[test]
    fn addresses_are_encoded() {
        assert_eq!(search_url("Sal Priadi", "Gala bunga matahari"), "https://lrclib.net/api/search?track_name=Gala%20bunga%20matahari&artist_name=Sal%20Priadi");
        assert_eq!(search_url("", "Fly & Run"), "https://lrclib.net/api/search?track_name=Fly%20%26%20Run");
    }

    #[test]
    fn lrc_lines_are_timed_and_sorted() {
        let l = parse_lrc("[ar:Someone]\n[00:12.50]First\n[00:05.00][01:00.00]Again\n[00:20]\nno time here\n[xx:yy]bad");
        assert_eq!(l, vec![(5.0, "Again".into()), (12.5, "First".into()), (20.0, String::new()), (60.0, "Again".into())]);
        assert_eq!(current(&l, 4.0), None);
        assert_eq!(current(&l, 12.5), Some(1));
        assert_eq!(current(&l, 59.0), Some(2));
        assert_eq!(next_change(&l, 12.5), Some(20.0));
        assert_eq!(next_change(&l, 61.0), None);
    }

    #[test]
    fn timed_words_of_the_right_length_win() {
        let json = r#"[
            {"duration": 300, "syncedLyrics": "[00:01.00]Long version", "plainLyrics": "Long version"},
            {"duration": 201, "syncedLyrics": null, "plainLyrics": "Plain\nwords"},
            {"duration": 202, "syncedLyrics": "[00:02.00]Right one", "plainLyrics": "Right one"}
        ]"#;
        assert_eq!(pick(json, 201.0), Some(Lyrics::Timed(vec![(2.0, "Right one".into())])));
        assert_eq!(pick(r#"[{"duration": 201, "plainLyrics": "Plain\nwords"}]"#, 201.0), Some(Lyrics::Plain(vec!["Plain".into(), "words".into()])));
        assert_eq!(pick(r#"[{"duration": 201, "instrumental": true}]"#, 201.0), Some(Lyrics::Instrumental));
        assert_eq!(pick("[]", 201.0), None);
        assert_eq!(pick("not json", 201.0), None);
        // Nothing near the length: take what there is.
        assert_eq!(pick(r#"[{"duration": 400, "syncedLyrics": "[00:01.00]Only"}]"#, 201.0), Some(Lyrics::Timed(vec![(1.0, "Only".into())])));
    }
}
