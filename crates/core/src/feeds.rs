//! Parsers for the few things that come from the network, and for Steam's own files.
use crate::date::Date;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Town {
    pub name: String,
    pub region: String,
    pub lat: f64,
    pub lon: f64,
}

/// Open-Meteo's geocoding answer: every town of that name, so the user can pick.
pub fn towns(json: &str) -> Vec<Town> {
    let v: Value = serde_json::from_str(json).unwrap_or_default();
    let s = |x: &Value, k: &str| x.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    v["results"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let region = [s(t, "admin1"), s(t, "country")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ");
            Some(Town { name: s(t, "name"), region, lat: t["latitude"].as_f64()?, lon: t["longitude"].as_f64()? })
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Clear,
    Partly,
    Cloudy,
    Fog,
    Rain,
    Snow,
    Storm,
}

pub fn sky(code: i64) -> Sky {
    match code {
        0 | 1 => Sky::Clear,
        2 => Sky::Partly,
        45 | 48 => Sky::Fog,
        51..=67 | 80..=82 => Sky::Rain,
        71..=77 | 85 | 86 => Sky::Snow,
        95.. => Sky::Storm,
        _ => Sky::Cloudy,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Weather {
    pub temp: f32,
    pub feels: f32,
    pub wind: f32,
    pub humidity: f32,
    pub sky: Sky,
    pub day: bool,
    /// Local hour, temperature, sky, chance of rain.
    pub hours: Vec<(u8, f32, Sky, f32)>,
    /// Date, low, high, sky.
    pub days: Vec<(Date, f32, f32, Sky)>,
}

pub fn weather(json: &str) -> Option<Weather> {
    let v: Value = serde_json::from_str(json).ok()?;
    let c = v.get("current")?;
    let f = |x: &Value| x.as_f64().unwrap_or(0.0) as f32;
    let now = c["time"].as_str()?;
    let h = &v["hourly"];
    let hours = h["time"]
        .as_array()?
        .iter()
        .enumerate()
        .filter(|(_, t)| t.as_str().is_some_and(|t| t >= now.get(..13).unwrap_or(now)))
        .take(24)
        .filter_map(|(i, t)| Some((t.as_str()?.get(11..13)?.parse().ok()?, f(&h["temperature_2m"][i]), sky(h["weather_code"][i].as_i64()?), f(&h["precipitation_probability"][i]))))
        .collect();
    let d = &v["daily"];
    let days = d["time"]
        .as_array()?
        .iter()
        .enumerate()
        .filter_map(|(i, t)| Some((Date::parse(t.as_str()?)?, f(&d["temperature_2m_min"][i]), f(&d["temperature_2m_max"][i]), sky(d["weather_code"][i].as_i64()?))))
        .collect();
    Some(Weather {
        temp: f(&c["temperature_2m"]),
        feels: f(&c["apparent_temperature"]),
        wind: f(&c["wind_speed_10m"]),
        humidity: f(&c["relative_humidity_2m"]),
        sky: sky(c["weather_code"].as_i64()?),
        day: c["is_day"].as_i64() != Some(0),
        hours,
        days,
    })
}

/// The public contributions calendar of a GitHub profile: `(date, level 0-4, count)`, oldest first.
pub fn contributions(html: &str) -> Vec<(Date, u8, u32)> {
    let attr = |tag: &str, k: &str| -> Option<String> {
        let s = tag.find(&format!("{k}=\""))? + k.len() + 2;
        Some(tag[s..].split('"').next()?.to_string())
    };
    let mut counts = std::collections::HashMap::new();
    for t in html.split("<tool-tip").skip(1) {
        let (Some(id), Some(text)) = (attr(t.split('>').next().unwrap_or(""), "for"), t.split('>').nth(1)) else { continue };
        let n = text.trim_start().split(' ').next().unwrap_or("").replace(',', "").parse::<u32>().unwrap_or(0);
        counts.insert(id, n);
    }
    let mut out: Vec<_> = html
        .split("<td")
        .skip(1)
        .filter_map(|t| {
            let tag = t.split('>').next()?;
            let date = Date::parse(&attr(tag, "data-date")?)?;
            let n = attr(tag, "id").and_then(|id| counts.get(&id).copied()).unwrap_or(0);
            Some((date, attr(tag, "data-level")?.parse().ok()?, n))
        })
        .collect();
    out.sort();
    out
}

/// A commit in a repository on this computer.
#[derive(Clone, Debug, PartialEq)]
pub struct Commit {
    /// The folder's name.
    pub repo: String,
    /// Seconds since 1970, UTC.
    pub at: i64,
    pub subject: String,
}

/// What `git log --format=%ct%x1f%s` printed for one repository.
pub fn git_log(repo: &str, text: &str) -> Vec<Commit> {
    text.lines()
        .filter_map(|l| {
            let (at, subject) = l.split_once('\u{1f}')?;
            Some(Commit { repo: repo.to_string(), at: at.trim().parse().ok()?, subject: subject.trim().to_string() })
        })
        .filter(|c| !c.subject.is_empty())
        .collect()
}

/// `"key" "value"` pairs anywhere in a Valve KeyValues file.
pub fn vdf<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    text.lines()
        .filter_map(|l| {
            let mut q = l.split('"');
            q.next()?;
            let k = q.next()?;
            q.next()?;
            let v = q.next()?;
            k.eq_ignore_ascii_case(key).then_some(v)
        })
        .collect()
}

/// When each Steam game was last played, by its number, from the `localconfig.vdf` of a Steam user: the `LastPlayed` of
/// every block under `apps`. After Smooth 0.7 (GPL-3.0).
pub fn played(text: &str) -> std::collections::HashMap<u32, i64> {
    let (mut blocks, mut name, mut out) = (Vec::<&str>::new(), "", std::collections::HashMap::new());
    for l in text.lines() {
        match l.trim() {
            "{" => blocks.push(name),
            "}" => drop(blocks.pop()),
            l => {
                let mut q = l.split('"');
                let (key, value) = (q.nth(1).unwrap_or(""), q.nth(1));
                name = key;
                if let ([.., apps, id], Some(v)) = (&blocks[..], value) {
                    if key.eq_ignore_ascii_case("LastPlayed") && apps.eq_ignore_ascii_case("apps") {
                        if let (Ok(id), Ok(v)) = (id.parse(), v.parse()) {
                            out.insert(id, v);
                        }
                    }
                }
            }
        }
    }
    out
}

/// What an address pasted as a calendar turns out to be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Calendar {
    /// An address to read, `webcal://` turned into `https://`.
    Feed(String),
    /// Google's public address, which only works for a calendar shared with everybody.
    Public(String),
    /// `http://`, which BarOK does not use.
    Plain,
    /// A page of Google Calendar, not the address of its events.
    GooglePage,
    /// Not an address at all.
    Nothing,
}

/// Sorts out an address pasted as a calendar.
pub fn calendar(text: &str) -> Calendar {
    let t = text.trim().trim_matches(['"', '<', '>']);
    let lower = t.to_ascii_lowercase();
    let url = if lower.starts_with("webcal://") || lower.starts_with("webcals://") { format!("https://{}", t.split_once("://").map_or("", |x| x.1)) } else { t.to_string() };
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("http://") {
        return Calendar::Plain;
    }
    let Some(rest) = lower.strip_prefix("https://") else { return Calendar::Nothing };
    if rest.is_empty() || rest.contains(char::is_whitespace) {
        return Calendar::Nothing;
    }
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if host.ends_with("google.com") && host.starts_with("calendar.") {
        if !rest.contains("/ical/") {
            return Calendar::GooglePage;
        }
        if rest.contains("/public/") {
            return Calendar::Public(url);
        }
    }
    Calendar::Feed(url)
}

#[cfg(test)]
mod tests {
    #[test]
    fn sorts_out_pasted_calendars() {
        use super::{calendar, Calendar::*};
        let secret = "https://calendar.google.com/calendar/ical/me%40gmail.com/private-0a1b2c/basic.ics";
        assert_eq!(calendar(&format!("  {secret}\n")), Feed(secret.into()));
        assert_eq!(calendar("webcal://p01-caldav.icloud.com/published/2/abc"), Feed("https://p01-caldav.icloud.com/published/2/abc".into()));
        assert_eq!(calendar("https://calendar.google.com/calendar/ical/me%40gmail.com/public/basic.ics"), Public("https://calendar.google.com/calendar/ical/me%40gmail.com/public/basic.ics".into()));
        assert_eq!(calendar("https://calendar.google.com/calendar/u/0/r/settings/calendar/bWU"), GooglePage);
        assert_eq!(calendar("https://calendar.google.com/calendar/embed?src=me%40gmail.com"), GooglePage);
        assert_eq!(calendar("http://example.com/a.ics"), Plain);
        for t in ["", "hello", "https://", "https://a b"] {
            assert_eq!(calendar(t), Nothing, "{t}");
        }
    }
    #[test]
    fn knows_when_a_game_was_played() {
        let t = "\"UserLocalConfigStore\"\n{\n\t\"friends\"\n\t{\n\t\t\"730\"\n\t\t{\n\t\t\t\"LastPlayed\"\t\t\"5\"\n\t\t}\n\t}\n\t\"Software\"\n\t{\n\t\t\"apps\"\n\t\t{\n\t\t\t\"730\"\n\t\t\t{\n\t\t\t\t\"LastPlayed\"\t\t\"1797000000\"\n\t\t\t\t\"cloud\"\n\t\t\t\t{\n\t\t\t\t\t\"LastPlayed\"\t\t\"1\"\n\t\t\t\t}\n\t\t\t}\n\t\t\t\"440\"\n\t\t\t{\n\t\t\t\t\"LastPlayed\"\t\t\"7\"\n\t\t\t}\n\t\t}\n\t}\n}\n";
        let all = super::played(t);
        assert_eq!((all.len(), all[&730], all[&440]), (2, 1797000000, 7));
        assert!(super::played("}}}\n\"\n{").is_empty());
    }
    #[test]
    fn commits_from_git_log() {
        let v = git_log("BarOK", "1798390000\u{1f}Keep a log of its own\n\nbad line\n1798380000\u{1f}  Up next looks like Aeri's own list \n1798370000\u{1f}\n");
        assert_eq!(
            v,
            vec![
                Commit { repo: "BarOK".into(), at: 1798390000, subject: "Keep a log of its own".into() },
                Commit { repo: "BarOK".into(), at: 1798380000, subject: "Up next looks like Aeri's own list".into() },
            ]
        );
    }
    use super::*;
    #[test]
    fn picks_a_london() {
        let t = towns(
            r#"{"results":[{"name":"London","admin1":"England","country":"United Kingdom","latitude":51.5,"longitude":-0.1},{"name":"London","admin1":"Ontario","country":"Canada","latitude":42.9,"longitude":-81.2}]}"#,
        );
        assert_eq!(t[1].region, "Ontario, Canada");
        assert!(towns("{}").is_empty() && towns("x").is_empty());
    }
    #[test]
    fn reads_weather() {
        let w = weather(
            r#"{"current":{"time":"2026-12-24T11:15","temperature_2m":5.1,"apparent_temperature":2.0,"wind_speed_10m":9,"relative_humidity_2m":80,"weather_code":61,"is_day":1},
          "hourly":{"time":["2026-12-24T10:00","2026-12-24T11:00","2026-12-24T12:00"],"temperature_2m":[4,5,6],"weather_code":[3,61,0],"precipitation_probability":[1,2,3]},
          "daily":{"time":["2026-12-24"],"temperature_2m_min":[1],"temperature_2m_max":[7],"weather_code":[95]}}"#,
        )
        .unwrap();
        assert_eq!((w.sky, w.hours.len(), w.hours[0].0, w.days[0].3), (Sky::Rain, 2, 11, Sky::Storm));
        assert!(weather("{}").is_none());
    }
    #[test]
    fn reads_contributions() {
        let h = r#"<td data-date="2026-12-24" id="d-0-1" data-level="3" role="x"></td><td data-date="2026-12-23" id="d-0-0" data-level="0"></td>
          <tool-tip id="t1" for="d-0-1" x>13 contributions on December 24th.</tool-tip><tool-tip for="d-0-0">No contributions on December 23rd.</tool-tip>"#;
        assert_eq!(contributions(h), [(Date::new(2026, 12, 23), 0, 0), (Date::new(2026, 12, 24), 3, 13)]);
    }
    #[test]
    fn reads_steam() {
        assert_eq!(vdf("\"AppState\"\n{\n\t\"appid\"\t\t\"322170\"\n\t\"name\"\t\t\"Geometry Dash\"\n}", "name"), ["Geometry Dash"]);
    }
}
