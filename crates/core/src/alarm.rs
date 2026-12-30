//! Alarms and shutdown timer scheduling/parsing (pure logic, unit-tested).
use crate::date::{Date, DAY};
use serde::{Deserialize, Serialize};

pub const WEEK: u8 = 0b111_1111;
pub const WORKDAYS: u8 = 0b001_1111;
pub const WEEKEND: u8 = 0b110_0000;
const LATE: i64 = 600;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alarm {
    pub minutes: i64,
    pub days: u8,
    pub label: String,
    pub on: bool,
    pub since: i64,
}

impl Alarm {
    pub fn once(&self) -> bool {
        self.days & WEEK == 0
    }
    pub fn next(&self, after: i64) -> Option<i64> {
        if !self.on {
            return None;
        }
        let after = if self.once() { self.since } else { after.max(self.since) };
        let day = Date::of(after);
        (0..=7).map(|i| day.add(i)).filter(|d| self.once() || self.days >> d.weekday() & 1 == 1).map(|d| d.at(self.minutes)).find(|t| *t > after)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Due {
    pub at: i64,
    pub label: String,
    pub late: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alarms {
    pub list: Vec<Alarm>,
    pub seen: i64,
}

impl Alarms {
    pub fn next(&self, now: i64) -> Option<(i64, &Alarm)> {
        self.list.iter().filter_map(|a| Some((a.next(now)?, a))).filter(|(t, _)| *t > now).min_by_key(|(t, _)| *t)
    }
    pub fn pass(&mut self, now: i64) -> Vec<Due> {
        let from = self.seen.clamp(now - DAY, now);
        let mut due = vec![];
        for a in &mut self.list {
            let Some(at) = a.next(from).filter(|t| *t <= now) else { continue };
            if a.once() {
                a.on = false;
            }
            due.push(Due { at, label: a.label.clone(), late: now - at > LATE });
        }
        self.seen = now;
        due
    }
}

const DAY_NAMES: [&[&str]; 7] = [
    &["mon", "monday"],
    &["tue", "tues", "tuesday"],
    &["wed", "wednesday"],
    &["thu", "thur", "thurs", "thursday"],
    &["fri", "friday"],
    &["sat", "saturday"],
    &["sun", "sunday"],
];

fn parse_clock(s: &str) -> Option<i64> {
    let s = s.trim().to_lowercase();
    let (body, pm) = if let Some(b) = s.strip_suffix("pm") {
        (b.trim(), Some(true))
    } else if let Some(b) = s.strip_suffix("am") {
        (b.trim(), Some(false))
    } else {
        (s.as_str(), None)
    };
    let (h, m) = if let Some((hs, ms)) = body.split_once(':').or_else(|| body.split_once('.')) {
        if ms.len() != 2 || !ms.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        (hs.parse::<i64>().ok()?, ms.parse::<i64>().ok()?)
    } else if pm.is_some() {
        (body.parse::<i64>().ok()?, 0)
    } else {
        return None;
    };
    let h = match pm {
        Some(true) if (1..=12).contains(&h) => h % 12 + 12,
        Some(false) if (1..=12).contains(&h) => h % 12,
        Some(_) => return None,
        None => h,
    };
    (0..24).contains(&h).then_some(())?;
    (0..60).contains(&m).then_some(h * 60 + m)
}

fn drop_joiner(words: &mut Vec<&str>) {
    if let Some(last) = words.last().map(|w| w.to_lowercase()) {
        if matches!(last.as_str(), "at" | "on" | "every" | "and") {
            words.pop();
        }
    }
}

/// Parse e.g. `"7:30 weekdays gym"`, `"7 pm take pills"`, `"9:00 every day vitamins"`.
pub fn parse_alarm(text: &str) -> Option<(i64, u8, String)> {
    let toks: Vec<&str> = text.split_whitespace().collect();
    let (mut at, mut days, mut words) = (None, 0u8, Vec::<&str>::new());
    let mut i = 0;
    while i < toks.len() {
        let low = toks[i].trim_matches([',', ';']).to_lowercase();
        let next = toks.get(i + 1).map(|t| t.trim_matches([',', ';']).to_lowercase()).unwrap_or_default();
        i += 1;
        if at.is_none() {
            let half = ["am", "pm"].contains(&next.as_str()).then(|| parse_clock(&format!("{low}{next}"))).flatten();
            let bare = || low.parse::<i64>().ok().filter(|h| i == 1 && (0..24).contains(h)).map(|h| h * 60);
            if let Some(m) = half.or_else(|| parse_clock(&low)).or_else(bare) {
                i += half.is_some() as usize;
                at = Some(m);
                drop_joiner(&mut words);
                continue;
            }
        }
        let several = match low.as_str() {
            "daily" | "everyday" => Some(WEEK),
            "every" if next == "day" => {
                i += 1;
                Some(WEEK)
            }
            "weekdays" | "workdays" => Some(WORKDAYS),
            "weekends" | "weekend" => Some(WEEKEND),
            "every" => Some(0),
            _ => DAY_NAMES.iter().position(|n| n.contains(&low.as_str()) || low.strip_suffix('s').is_some_and(|l| n.contains(&l))).map(|d| 1 << d),
        };
        match several {
            Some(d) => {
                days |= d;
                drop_joiner(&mut words);
            }
            None => words.push(toks[i - 1]),
        }
    }
    Some((at?, days, words.join(" ").trim_matches([',', ' ']).to_string()))
}

/// Parse a shutdown/sleep target: clock time (`"23:30"`, `"11:30 pm"`) or duration (`"45"`, `"1h 30m"`).
pub fn parse_until(text: &str, now: i64) -> Option<i64> {
    let low = text.trim().to_lowercase();
    let body = ["at ", "in "].iter().find_map(|j| low.strip_prefix(j)).unwrap_or(&low).trim();
    match parse_clock(&body.replace(' ', "")) {
        Some(m) => {
            let at = Date::of(now).at(m);
            Some(if at > now { at - now } else { at + DAY - now })
        }
        None => crate::quickadd::duration(body),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const THURSDAY: Date = Date { y: 2026, m: 12, d: 24 };
    fn alarm(minutes: i64, days: u8, since: i64) -> Alarm {
        Alarm { minutes, days, label: "x".into(), on: true, since }
    }
    #[test]
    fn rings_next() {
        let noon = THURSDAY.at(720);
        assert_eq!(alarm(780, 0, noon).next(noon), Some(THURSDAY.at(780)));
        assert_eq!(alarm(450, 0, noon).next(noon), Some(THURSDAY.add(1).at(450)));
        assert_eq!(alarm(450, WORKDAYS, noon).next(THURSDAY.add(1).at(600)), Some(THURSDAY.add(4).at(450)));
        assert_eq!(alarm(450, WEEKEND, noon).next(noon), Some(THURSDAY.add(2).at(450)));
        assert_eq!(Alarm { on: false, ..alarm(780, WEEK, noon) }.next(noon), None);
    }
    #[test]
    fn rings_once_and_only_once() {
        let set = THURSDAY.at(420);
        let mut a = Alarms { list: vec![alarm(450, 0, set), alarm(450, WEEK, set)], seen: set };
        assert!(a.pass(THURSDAY.at(449)).is_empty());
        let due = a.pass(THURSDAY.at(450));
        assert_eq!(due.len(), 2);
        assert!(!a.list[0].on && a.list[1].on);
        assert!(a.pass(THURSDAY.at(450) + 1).is_empty());
    }
    #[test]
    fn parses_alarms_and_until() {
        assert_eq!(parse_alarm("7:30"), Some((450, 0, "".into())));
        assert_eq!(parse_alarm("7 pm take pills"), Some((1140, 0, "take pills".into())));
        assert_eq!(parse_alarm("Gym at 6:15 weekdays"), Some((375, WORKDAYS, "Gym".into())));
        assert_eq!(parse_alarm("9:00 every day vitamins"), Some((540, WEEK, "vitamins".into())));
        assert_eq!(parse_alarm("gym"), None);
        let now = Date::new(2026, 12, 24).at(23 * 60);
        assert_eq!(parse_until("23:30", now), Some(1800));
        assert_eq!(parse_until("11:30 pm", now), Some(1800));
        assert_eq!(parse_until("in 45 min", now), Some(2700));
        assert_eq!(parse_until("1h 30m", now), Some(5400));
        assert_eq!(parse_until("23:00", now), Some(DAY));
    }
}
