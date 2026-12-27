//! User settings: `key = value` lines in Deadline.txt, next to the exe.

use std::io;
use std::path::{Path, PathBuf};

use chrono::NaiveDate;

use crate::overlay::readout::{self, Readout};

const DOB: &str = "date_of_birth";
const LIVE_DATA: &str = "live_data";
const OVERLAY: &str = "overlay";

pub struct Settings {
    path: PathBuf,
    pub dob: Option<NaiveDate>,
    /// Whether the app may go online. `None` until the user has been asked.
    pub live_data: Option<bool>,
    /// What the overlay shows, from top to bottom. Never empty.
    pub overlay: Vec<Readout>,
}

impl Settings {
    pub fn load() -> Self {
        let dir = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf)).unwrap_or_default();
        Self::load_from(dir.join("Deadline.txt"))
    }

    pub fn load_from(path: PathBuf) -> Self {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let get = |key: &str| text.lines().filter_map(split).find(|(k, _)| *k == key).map(|(_, value)| value);
        Self {
            dob: get(DOB).and_then(|v| NaiveDate::parse_from_str(v, "%Y-%m-%d").ok()),
            live_data: get(LIVE_DATA).and_then(|v| match v {
                "yes" => Some(true),
                "no" => Some(false),
                _ => None,
            }),
            overlay: Some(readout::parse(get(OVERLAY).unwrap_or_default()))
                .filter(|list| !list.is_empty())
                .unwrap_or_else(|| vec![readout::DEFAULT]),
            path,
        }
    }

    pub fn set_dob(&mut self, dob: NaiveDate) -> io::Result<()> {
        self.dob = Some(dob);
        self.write(DOB, &dob.to_string())
    }

    pub fn set_live_data(&mut self, on: bool) -> io::Result<()> {
        self.live_data = Some(on);
        self.write(LIVE_DATA, if on { "yes" } else { "no" })
    }

    pub fn set_overlay(&mut self, overlay: Vec<Readout>) -> io::Result<()> {
        self.overlay = overlay;
        self.write(OVERLAY, &readout::to_text(&self.overlay))
    }

    /// Replaces or adds one line, leaving the rest of the file alone.
    fn write(&self, key: &str, value: &str) -> io::Result<()> {
        let old = match std::fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        let mut lines: Vec<&str> = old.lines().collect();
        let new = format!("{key} = {value}");
        match lines.iter().position(|line| split(line).is_some_and(|(k, _)| k == key)) {
            Some(i) => lines[i] = &new,
            None => lines.push(&new),
        }
        std::fs::write(&self.path, lines.join("\n") + "\n")
    }
}

fn split(line: &str) -> Option<(&str, &str)> {
    line.split_once('=').map(|(key, value)| (key.trim(), value.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_keeps_other_lines() {
        let path = std::env::temp_dir().join(format!("deadline-test-{}.txt", std::process::id()));
        std::fs::write(&path, "# note\ndate_of_birth = nonsense\nother = 1\n").unwrap();
        let mut settings = Settings::load_from(path.clone());
        assert_eq!((settings.dob, settings.live_data), (None, None));
        let dob = NaiveDate::from_ymd_opt(2000, 2, 29).unwrap();
        settings.set_dob(dob).unwrap();
        settings.set_live_data(true).unwrap();
        settings.set_live_data(false).unwrap();
        assert_eq!(settings.overlay, [readout::DEFAULT]);
        settings.set_overlay(vec![Readout::Heartbeats, Readout::FreeHours]).unwrap();
        let again = Settings::load_from(path.clone());
        assert_eq!((again.dob, again.live_data), (Some(dob), Some(false)));
        assert_eq!(again.overlay, [Readout::Heartbeats, Readout::FreeHours]);
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, "# note\ndate_of_birth = 2000-02-29\nother = 1\nlive_data = no\noverlay = heartbeats, free hours\n");
        std::fs::remove_file(path).unwrap();
    }
}
