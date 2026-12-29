//! Reminders before events: what starts soon and has not been mentioned yet.
use std::collections::HashSet;

/// Something that starts soon.
#[derive(Clone, Debug, PartialEq)]
pub struct Soon {
    /// The same for the same event, so it is mentioned once.
    pub key: String,
    pub title: String,
    /// Local seconds.
    pub start: i64,
}

impl Soon {
    pub fn new(start: i64, title: &str) -> Self {
        Soon { key: format!("{start}|{title}"), title: title.to_string(), start }
    }
}

/// What starts after `now` and within `lead` seconds, not mentioned yet; the earliest first. Nothing when `lead` is 0.
pub fn due(items: &[(i64, String)], now: i64, lead: i64, told: &HashSet<String>) -> Vec<Soon> {
    if lead <= 0 {
        return vec![];
    }
    let mut v: Vec<Soon> = items.iter().filter(|(start, _)| *start > now && start - now <= lead).map(|(s, t)| Soon::new(*s, t)).filter(|s| !told.contains(&s.key)).collect();
    v.sort_by(|a, b| a.start.cmp(&b.start).then(a.title.cmp(&b.title)));
    v.dedup_by(|a, b| a.key == b.key);
    v
}

/// Whole minutes until `start`, never less than 0.
pub fn minutes_left(start: i64, now: i64) -> i64 {
    ((start - now).max(0) + 59) / 60
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_starts_within_the_lead_once() {
        let items = vec![(1000, "late".to_string()), (400, "soon".to_string()), (50, "started".to_string()), (400, "soon".to_string())];
        let mut told = HashSet::new();
        let v = due(&items, 100, 30 * 60, &told);
        assert_eq!(v.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(), ["soon", "late"]);
        told.insert(v[0].key.clone());
        assert_eq!(due(&items, 100, 30 * 60, &told).len(), 1);
        assert_eq!(due(&items, 100, 600, &HashSet::new()).len(), 1);
        assert!(due(&items, 100, 0, &HashSet::new()).is_empty());
        assert_eq!(minutes_left(400, 100), 5);
        assert_eq!(minutes_left(401, 100), 6);
        assert_eq!(minutes_left(10, 100), 0);
    }
}
