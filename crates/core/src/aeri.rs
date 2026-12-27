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
                })
            })
            .collect(),
    )
}

/// Play the song at `index` of the queue, but only if it is still the same song there.
pub fn jump(index: usize, id: &str) -> String {
    json!({ "cmd": "jump", "value": index, "id": id }).to_string()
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
        assert_eq!(v[0], Upcoming { index: 4, id: "b".into(), title: "pick up the phone".into(), artist: "Henry Moodie".into(), duration: Some(185) });
        assert_eq!((v[1].index, v[1].duration), (5, None));
        assert_eq!(up_next(r#"{"up_next":[]}"#), Some(vec![]));
        assert_eq!(up_next(r#"{"title":"x"}"#), None);
        assert_eq!(up_next("not json"), None);
    }

    #[test]
    fn a_jump_names_the_place_and_the_song() {
        let v: Value = serde_json::from_str(&jump(7, "x\"y")).unwrap();
        assert_eq!((v["cmd"].as_str(), v["value"].as_u64(), v["id"].as_str()), (Some("jump"), Some(7), Some("x\"y")));
    }
}
