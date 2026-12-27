//! Aeri, the music player, tells programs on this computer what it plays and what comes next, once
//! "Stream Deck" is on in its settings: a WebSocket on `127.0.0.1:26540` that sends the whole state as JSON.
use serde_json::{json, Value};

/// Where Aeri listens. Not `localhost`, which can resolve to IPv6, where it does not.
pub const PORT: u16 = 26540;

/// A song still to come.
#[derive(Clone, Debug, PartialEq)]
pub struct Upcoming {
    /// Its place in Aeri's queue when it was sent.
    pub index: usize,
    pub id: String,
    pub title: String,
    pub artist: String,
    /// Seconds, when known.
    pub duration: Option<u32>,
    /// The picture of the song, on YouTube's servers.
    pub cover: Option<String>,
}

/// What comes after the song that plays, from one message of Aeri.
pub fn up_next(json: &str) -> Option<Vec<Upcoming>> {
    let v: Value = serde_json::from_str(json).ok()?;
    let rows = v.get("up_next")?.as_array()?;
    Some(
        rows.iter()
            .filter_map(|r| {
                Some(Upcoming {
                    index: usize::try_from(r.get("index")?.as_u64()?).ok()?,
                    id: r.get("id")?.as_str()?.to_string(),
                    title: r.get("title").and_then(|t| t.as_str()).unwrap_or_default().to_string(),
                    artist: r.get("artist").and_then(|t| t.as_str()).unwrap_or_default().to_string(),
                    duration: r.get("duration").and_then(|d| d.as_u64()).and_then(|d| u32::try_from(d).ok()),
                    cover: r.get("cover_url").and_then(|c| c.as_str()).filter(|c| cover_allowed(c)).map(str::to_string),
                })
            })
            .collect(),
    )
}

/// Play the song at `index` of the queue, but only if it is still the same song there.
pub fn jump(index: usize, id: &str) -> String {
    json!({ "cmd": "jump", "value": index, "id": id }).to_string()
}

/// Take the song at `index` out of the queue, but only if it is still the same song there.
pub fn remove(index: usize, id: &str) -> String {
    json!({ "cmd": "remove", "value": index, "id": id }).to_string()
}

/// Only pictures from YouTube's own servers are fetched: an address handed over by another
/// program must not send BarOK anywhere else.
pub fn cover_allowed(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default().to_ascii_lowercase();
    !host.contains(['@', ':']) && ["googleusercontent.com", "ytimg.com", "ggpht.com"].iter().any(|d| host == *d || host.ends_with(&format!(".{d}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_comes_next_is_read_from_a_message() {
        let msg = r#"{"id":"a","index":3,"title":"you were there for me","artist":"Henry Moodie","playing":true,
            "up_next":[{"index":4,"id":"b","title":"pick up the phone","artist":"Henry Moodie","cover_url":null,"duration":185},
                       {"index":5,"id":"c","title":"Breathe","artist":"","duration":null},
                       {"index":"bad","id":"d","title":"skipped"}]}"#;
        let v = up_next(msg).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0], Upcoming { index: 4, id: "b".into(), title: "pick up the phone".into(), artist: "Henry Moodie".into(), duration: Some(185), cover: None });
        assert_eq!((v[1].index, v[1].duration), (5, None));
        assert_eq!(up_next(r#"{"up_next":[]}"#), Some(vec![]));
        assert_eq!(up_next(r#"{"title":"x"}"#), None);
        assert_eq!(up_next("not json"), None);
    }

    #[test]
    fn covers_come_only_from_youtube() {
        assert!(cover_allowed("https://lh3.googleusercontent.com/abc=w544-h544"));
        assert!(cover_allowed("https://i.ytimg.com/vi/x/hqdefault.jpg"));
        assert!(cover_allowed("https://yt3.ggpht.com/x"));
        for bad in ["http://i.ytimg.com/x", "https://ytimg.com.evil.test/x", "https://evil.test/ytimg.com", "https://user@i.ytimg.com/x", "https://i.ytimg.com:444/x", "file:///C:/x"] {
            assert!(!cover_allowed(bad), "{bad}");
        }
        let v = up_next(r#"{"up_next":[{"index":1,"id":"a","cover_url":"https://evil.test/a.jpg"},{"index":2,"id":"b","cover_url":"https://i.ytimg.com/b.jpg"}]}"#).unwrap();
        assert_eq!((v[0].cover.as_deref(), v[1].cover.as_deref()), (None, Some("https://i.ytimg.com/b.jpg")));
    }

    #[test]
    fn a_jump_names_the_place_and_the_song() {
        let v: Value = serde_json::from_str(&jump(7, "x\"y")).unwrap();
        assert_eq!((v["cmd"].as_str(), v["value"].as_u64(), v["id"].as_str()), (Some("jump"), Some(7), Some("x\"y")));
        let v: Value = serde_json::from_str(&remove(3, "z")).unwrap();
        assert_eq!((v["cmd"].as_str(), v["value"].as_u64(), v["id"].as_str()), (Some("remove"), Some(3), Some("z")));
    }
}
