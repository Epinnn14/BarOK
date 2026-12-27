//! The signed-in GitHub account, as GitHub's own command line (`gh`) sees it: every contribution, private
//! ones too, the repositories pushed to last, and what waits for an answer. BarOK runs `gh` and reads what it
//! prints; the sign-in stays with `gh`, and BarOK never sees a password or a token.
use crate::date::{Date, DAY};
use serde_json::Value;

/// One question for everything the panel shows.
pub const QUERY: &str = "query { viewer { login name avatarUrl(size: 96) \
contributionsCollection { contributionCalendar { totalContributions weeks { contributionDays { date contributionCount contributionLevel } } } } \
repositories(first: 5, ownerAffiliations: OWNER, orderBy: {field: PUSHED_AT, direction: DESC}) { nodes { name isPrivate pushedAt stargazerCount primaryLanguage { name color } } } \
pullRequests(states: OPEN) { totalCount } issues(states: OPEN) { totalCount } } }";

#[derive(Clone, Debug, PartialEq)]
pub struct Repo {
    pub name: String,
    pub private: bool,
    /// Seconds since 1970, UTC.
    pub pushed: i64,
    pub stars: u32,
    /// The main language and its colour on GitHub, `#rrggbb`.
    pub language: Option<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Profile {
    pub login: String,
    pub name: String,
    /// Only from GitHub's own picture server.
    pub avatar: Option<String>,
    /// Each day of the last year: date, level 0–4, count.
    pub days: Vec<(Date, u8, u32)>,
    /// All contributions of the last year.
    pub year: u32,
    pub repos: Vec<Repo>,
    pub pull_requests: u32,
    pub issues: u32,
    /// Unread notifications, as many as were asked for at most.
    pub unread: u32,
}

/// Only GitHub's picture server: an address in an answer must not send BarOK anywhere else.
pub fn avatar_allowed(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else { return false };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default().to_ascii_lowercase();
    host == "avatars.githubusercontent.com"
}

/// `2026-12-28T10:05:00Z` in seconds since 1970, UTC.
pub fn utc(iso: &str) -> Option<i64> {
    let (d, t) = iso.trim().trim_end_matches('Z').split_once('T')?;
    let date = Date::parse(d)?;
    let mut hms = t.split(':').map(|p| p.split('.').next().unwrap_or(p).parse::<i64>().ok());
    let (h, m, s) = (hms.next()??, hms.next()??, hms.next().flatten().unwrap_or(0));
    Some(date.days() * DAY + h * 3600 + m * 60 + s)
}

fn level(s: &str) -> u8 {
    match s {
        "FIRST_QUARTILE" => 1,
        "SECOND_QUARTILE" => 2,
        "THIRD_QUARTILE" => 3,
        "FOURTH_QUARTILE" => 4,
        _ => 0,
    }
}

/// What `gh api graphql` answered to [`QUERY`].
pub fn read(json: &str) -> Option<Profile> {
    let v: Value = serde_json::from_str(json).ok()?;
    let me = v.pointer("/data/viewer")?;
    let text = |x: &Value, p: &str| x.pointer(p).and_then(|s| s.as_str()).unwrap_or_default().to_string();
    let count = |x: &Value, p: &str| x.pointer(p).and_then(|n| n.as_u64()).unwrap_or(0) as u32;
    let calendar = me.pointer("/contributionsCollection/contributionCalendar")?;
    let mut days: Vec<(Date, u8, u32)> = calendar
        .get("weeks")?
        .as_array()?
        .iter()
        .flat_map(|w| w.get("contributionDays").and_then(|d| d.as_array()).cloned().unwrap_or_default())
        .filter_map(|d| Some((Date::parse(d.get("date")?.as_str()?)?, level(d.get("contributionLevel").and_then(|l| l.as_str()).unwrap_or("")), d.get("contributionCount")?.as_u64()? as u32)))
        .collect();
    days.sort();
    let repos = me
        .pointer("/repositories/nodes")
        .and_then(|n| n.as_array())
        .into_iter()
        .flatten()
        .filter_map(|r| {
            let language = r.get("primaryLanguage").filter(|l| !l.is_null()).map(|l| (text(l, "/name"), text(l, "/color")));
            Some(Repo {
                name: r.get("name")?.as_str()?.to_string(),
                private: r.get("isPrivate").and_then(|p| p.as_bool()).unwrap_or(false),
                pushed: utc(r.get("pushedAt")?.as_str()?)?,
                stars: count(r, "/stargazerCount"),
                language,
            })
        })
        .collect();
    let avatar = Some(text(me, "/avatarUrl")).filter(|a| avatar_allowed(a));
    Some(Profile {
        login: text(me, "/login"),
        name: text(me, "/name"),
        avatar,
        days,
        year: count(calendar, "/totalContributions"),
        repos,
        pull_requests: count(me, "/pullRequests/totalCount"),
        issues: count(me, "/issues/totalCount"),
        unread: 0,
    })
}

/// How many notifications `gh api notifications` listed: those not read yet.
pub fn unread(json: &str) -> u32 {
    serde_json::from_str::<Value>(json).ok().and_then(|v| v.as_array().map(|a| a.len() as u32)).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER: &str = r##"{"data":{"viewer":{"login":"Epinnn14","name":"Kevin","avatarUrl":"https://avatars.githubusercontent.com/u/1?s=96&v=4",
        "contributionsCollection":{"contributionCalendar":{"totalContributions":812,"weeks":[
            {"contributionDays":[{"date":"2026-12-27","contributionCount":0,"contributionLevel":"NONE"},{"date":"2026-12-28","contributionCount":9,"contributionLevel":"THIRD_QUARTILE"}]},
            {"contributionDays":[{"date":"2026-12-20","contributionCount":3,"contributionLevel":"FIRST_QUARTILE"}]}]}},
        "repositories":{"nodes":[{"name":"BarOK","isPrivate":true,"pushedAt":"2026-12-28T10:05:00Z","stargazerCount":0,"primaryLanguage":{"name":"Rust","color":"#dea584"}},
            {"name":"notes","isPrivate":false,"pushedAt":"2026-12-01T00:00:00Z","stargazerCount":2,"primaryLanguage":null}]},
        "pullRequests":{"totalCount":1},"issues":{"totalCount":4}}}}"##;

    #[test]
    fn a_whole_profile_is_read() {
        let p = read(ANSWER).unwrap();
        assert_eq!((p.login.as_str(), p.name.as_str(), p.year, p.pull_requests, p.issues), ("Epinnn14", "Kevin", 812, 1, 4));
        assert_eq!(p.avatar.as_deref(), Some("https://avatars.githubusercontent.com/u/1?s=96&v=4"));
        assert_eq!(p.days, vec![(Date::new(2026, 12, 20), 1, 3), (Date::new(2026, 12, 27), 0, 0), (Date::new(2026, 12, 28), 3, 9)]);
        assert_eq!(p.repos.len(), 2);
        assert_eq!(p.repos[0], Repo { name: "BarOK".into(), private: true, pushed: utc("2026-12-28T10:05:00Z").unwrap(), stars: 0, language: Some(("Rust".into(), "#dea584".into())) });
        assert_eq!((p.repos[1].language.clone(), p.repos[1].stars), (None, 2));
    }

    #[test]
    fn errors_and_strangers_are_left_out() {
        assert_eq!(read(r#"{"message":"Bad credentials"}"#), None);
        assert_eq!(read("not json"), None);
        let other = ANSWER.replace("https://avatars.githubusercontent.com/u/1?s=96&v=4", "https://evil.test/a.png");
        assert_eq!(read(&other).unwrap().avatar, None);
        assert!(!avatar_allowed("https://avatars.githubusercontent.com.evil.test/x"));
        assert_eq!(unread(r#"[{"id":"1"},{"id":"2"}]"#), 2);
        assert_eq!(unread(r#"{"message":"x"}"#), 0);
    }

    #[test]
    fn times_from_github() {
        assert_eq!(utc("1970-01-02T00:00:01Z"), Some(DAY + 1));
        assert_eq!(utc("2026-12-28T10:05:00.123Z"), Some(Date::new(2026, 12, 28).days() * DAY + 10 * 3600 + 5 * 60));
        assert_eq!(utc("yesterday"), None);
    }
}
