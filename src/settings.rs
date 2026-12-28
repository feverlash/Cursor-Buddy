//! Settings & rotation schedule matching CursorBuddy.exe `Settings.cs` and `Rotation.cs`.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MINUTE_STEPS: &[i32] = &[1, 2, 3, 5, 10, 15, 20, 30, 45];
pub const HOUR_STEPS: &[i32] = &[1, 2, 3, 4, 6, 8, 12, 24];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotateMode {
    Off,
    Minutes,
    Hours,
    Start,
}

impl RotateMode {
    pub fn as_str(self) -> &'static str {
        match self {
            RotateMode::Off => "off",
            RotateMode::Minutes => "minutes",
            RotateMode::Hours => "hours",
            RotateMode::Start => "start",
        }
    }
    pub fn parse(s: &str) -> Self {
        match s {
            "minutes" => RotateMode::Minutes,
            "hours" => RotateMode::Hours,
            "start" => RotateMode::Start,
            _ => RotateMode::Off,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub sound: bool,
    pub hide_fullscreen: bool,
    pub pointer_charm: bool,
    pub colour: String,
    pub rotate: RotateMode,
    pub every_minutes: i32,
    pub every_hours: i32,
    pub cast: Vec<String>,
    pub turned_unix: u64,
    pub logon: i64,
    pub size: f64,
    pub sleep_after: f64,
    pub start_at_login: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sound: true,
            hide_fullscreen: true,
            pointer_charm: true,
            colour: "Cat Orange".to_string(),
            rotate: RotateMode::Off,
            every_minutes: 30,
            every_hours: 1,
            cast: Vec::new(),
            turned_unix: now_unix(),
            logon: 0,
            size: 1.0,
            sleep_after: 30.0,
            start_at_login: false,
        }
    }
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl Settings {
    pub fn scale(&self) -> f64 {
        self.size * 0.8
    }

    pub fn file_path() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("settings.txt")))
            .unwrap_or_else(|| PathBuf::from("settings.txt"))
    }

    pub fn load(valid_names: &[&str]) -> Self {
        let mut s = Self::default();
        let Ok(raw) = fs::read_to_string(Self::file_path()) else {
            return s;
        };
        for line in raw.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let flag = v == "1";
            match k.trim() {
                "sound" => s.sound = flag,
                "hidefullscreen" => s.hide_fullscreen = flag,
                "yarnpointer" => s.pointer_charm = flag,
                "startatlogin" => s.start_at_login = flag,
                "colour" => {
                    if valid_names.contains(&v) {
                        s.colour = v.to_string();
                    } else {
                        let cat = format!("Cat {v}");
                        if valid_names.contains(&cat.as_str()) {
                            s.colour = cat;
                        }
                    }
                }
                "rotate" => s.rotate = RotateMode::parse(v),
                "everyminutes" => {
                    if let Ok(n) = v.parse::<i32>() {
                        if MINUTE_STEPS.contains(&n) {
                            s.every_minutes = n;
                        }
                    }
                }
                "everyhours" => {
                    if let Ok(n) = v.parse::<i32>() {
                        if HOUR_STEPS.contains(&n) {
                            s.every_hours = n;
                        }
                    }
                }
                "cast" => {
                    s.cast.clear();
                    for item in v.split(',') {
                        if valid_names.contains(&item) && !s.cast.iter().any(|x| x == item) {
                            s.cast.push(item.to_string());
                        }
                    }
                }
                "turned" => {
                    if let Ok(ts) = v.parse::<u64>() {
                        s.turned_unix = ts;
                    }
                }
                "logon" => {
                    if let Ok(l) = v.parse::<i64>() {
                        s.logon = l;
                    }
                }
                "sleepafter" => {
                    if let Ok(f) = v.parse::<f64>() {
                        if f.is_finite() && f >= 1.0 {
                            s.sleep_after = f;
                        }
                    }
                }
                "size" => {
                    if let Ok(f) = v.parse::<f64>() {
                        if f.is_finite() && (0.4..=3.0).contains(&f) {
                            s.size = f;
                        }
                    }
                }
                _ => {}
            }
        }
        s
    }

    pub fn save(&self) {
        let content = [
            format!("sound={}", if self.sound { 1 } else { 0 }),
            format!("hidefullscreen={}", if self.hide_fullscreen { 1 } else { 0 }),
            format!("yarnpointer={}", if self.pointer_charm { 1 } else { 0 }),
            format!("startatlogin={}", if self.start_at_login { 1 } else { 0 }),
            format!("colour={}", self.colour),
            format!("rotate={}", self.rotate.as_str()),
            format!("everyminutes={}", self.every_minutes),
            format!("everyhours={}", self.every_hours),
            format!("cast={}", self.cast.join(",")),
            format!("turned={}", self.turned_unix),
            format!("logon={}", self.logon),
            format!("size={:.2}", self.size),
            format!("sleepafter={:.1}", self.sleep_after),
        ]
        .join("\n");
        let _ = fs::write(Self::file_path(), content);
    }

    pub fn next_in_rotation(&self, all_names: &[&str]) -> Option<String> {
        let idx = all_names.iter().position(|n| *n == self.colour).unwrap_or(0);
        for step in 1..all_names.len() {
            let candidate = all_names[(idx + step) % all_names.len()];
            if self.cast.iter().any(|c| c == candidate) {
                return Some(candidate.to_string());
            }
        }
        None
    }

    pub fn restart_rotation(&mut self, logon_time: i64) {
        if self.rotate != RotateMode::Off && !self.cast.iter().any(|c| c == &self.colour) {
            self.cast.push(self.colour.clone());
        }
        self.turned_unix = now_unix();
        self.logon = logon_time;
    }

    pub fn check_rotation(&mut self, all_names: &[&str], launch: bool, logon_time: i64) -> bool {
        let now = now_unix();
        let due = match self.rotate {
            RotateMode::Minutes => {
                let secs = (self.every_minutes.max(1) as u64) * 60;
                now >= self.turned_unix.saturating_add(secs) || self.turned_unix > now + 60
            }
            RotateMode::Hours => {
                let secs = (self.every_hours.max(1) as u64) * 3600;
                now >= self.turned_unix.saturating_add(secs) || self.turned_unix > now + 60
            }
            RotateMode::Start => launch && (self.logon == 0 || logon_time != self.logon),
            RotateMode::Off => false,
        };
        if !due {
            return false;
        }
        let next = self.next_in_rotation(all_names);
        if let Some(ref name) = next {
            self.colour = name.clone();
        }
        self.restart_rotation(logon_time);
        self.save();
        next.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_advances_through_cast() {
        let names = ["KING MAN", "BABII", "POLCASAN", "Cat Orange"];
        let mut s = Settings::default();
        s.colour = "BABII".to_string();
        s.cast = vec!["BABII".to_string(), "Cat Orange".to_string()];
        s.rotate = RotateMode::Minutes;
        s.every_minutes = 1;
        s.turned_unix = 0;
        assert!(s.check_rotation(&names, false, 123));
        assert_eq!(s.colour, "Cat Orange");
        assert_eq!(s.logon, 123);
    }

    #[test]
    fn rotation_off_never_changes() {
        let names = ["KING MAN", "BABII"];
        let mut s = Settings::default();
        s.colour = "BABII".to_string();
        s.cast = vec!["KING MAN".to_string()];
        s.rotate = RotateMode::Off;
        assert!(!s.check_rotation(&names, true, 999));
        assert_eq!(s.colour, "BABII");
    }
}
