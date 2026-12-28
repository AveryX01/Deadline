//! User settings: `key = value` lines in Deadline.txt, next to the exe.

use std::io;
use std::path::{Path, PathBuf};

use chrono::NaiveDate;

use crate::overlay::readout::{self, Readout};
use crate::period::Mode;

const DOB: &str = "date_of_birth";
const LIVE_DATA: &str = "live_data";
const OVERLAY: &str = "overlay";
const PERIOD_OVERLAY: &str = "period_overlay";
const MODE: &str = "mode";
/// One line for each.
const NOTE: &str = "note";
const NOTE_SECS: &str = "note_seconds";

const DEFAULT_NOTE_SECS: u64 = 600;

pub struct Settings {
    path: PathBuf,
    pub dob: Option<NaiveDate>,
    /// Whether the app may go online. `None` until the user has been asked.
    pub live_data: Option<bool>,
    pub mode: Mode,
    /// What the overlay shows for a life, from top to bottom. Never empty.
    pub overlay: Vec<Readout>,
    /// The same for a year or quarter.
    pub period_overlay: Vec<Readout>,
    /// Shown on the overlay in turns, for a year or quarter.
    pub notes: Vec<String>,
    /// How long each note stays.
    pub note_secs: u64,
}

impl Settings {
    pub fn load() -> Self {
        let dir = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf)).unwrap_or_default();
        Self::load_from(dir.join("Deadline.txt"))
    }

    pub fn load_from(path: PathBuf) -> Self {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let get = |key: &str| text.lines().filter_map(split).find(|(k, _)| *k == key).map(|(_, value)| value);
        let readouts = |key, mode| {
            let mut list = readout::parse(get(key).unwrap_or_default());
            list.retain(|readout| readout::choices(mode).contains(readout));
            if list.is_empty() { vec![readout::default(mode)] } else { list }
        };
        Self {
            dob: get(DOB).and_then(|v| NaiveDate::parse_from_str(v, "%Y-%m-%d").ok()),
            live_data: get(LIVE_DATA).and_then(|v| match v {
                "yes" => Some(true),
                "no" => Some(false),
                _ => None,
            }),
            mode: get(MODE).and_then(Mode::parse).unwrap_or(Mode::DEFAULT),
            overlay: readouts(OVERLAY, Mode::Life),
            period_overlay: readouts(PERIOD_OVERLAY, Mode::Quarter),
            notes: text.lines().filter_map(split).filter(|(k, _)| *k == NOTE).filter_map(|(_, v)| clean(v)).collect(),
            note_secs: get(NOTE_SECS).and_then(|v| v.parse().ok()).filter(|&s| s > 0).unwrap_or(DEFAULT_NOTE_SECS),
            path,
        }
    }

    /// Again from the same file.
    pub fn reload(&mut self) {
        *self = Self::load_from(std::mem::take(&mut self.path));
    }

    pub fn set_dob(&mut self, dob: NaiveDate) -> io::Result<()> {
        self.dob = Some(dob);
        self.write(DOB, &dob.to_string())
    }

    pub fn set_live_data(&mut self, on: bool) -> io::Result<()> {
        self.live_data = Some(on);
        self.write(LIVE_DATA, if on { "yes" } else { "no" })
    }

    pub fn set_mode(&mut self, mode: Mode) -> io::Result<()> {
        self.mode = mode;
        self.write(MODE, &mode.name().to_lowercase())
    }

    /// What the overlay shows in the current mode.
    pub fn readouts(&self) -> &[Readout] {
        match self.mode {
            Mode::Life => &self.overlay,
            Mode::Year | Mode::Quarter => &self.period_overlay,
        }
    }

    pub fn set_readouts(&mut self, readouts: Vec<Readout>) -> io::Result<()> {
        let text = readout::to_text(&readouts);
        match self.mode {
            Mode::Life => {
                self.overlay = readouts;
                self.write(OVERLAY, &text)
            }
            Mode::Year | Mode::Quarter => {
                self.period_overlay = readouts;
                self.write(PERIOD_OVERLAY, &text)
            }
        }
    }

    pub fn set_notes(&mut self, notes: Vec<String>) -> io::Result<()> {
        self.notes = notes;
        self.write_all(NOTE, &self.notes)
    }

    pub fn set_note_secs(&mut self, secs: u64) -> io::Result<()> {
        self.note_secs = secs;
        self.write(NOTE_SECS, &secs.to_string())
    }

    fn write(&self, key: &str, value: &str) -> io::Result<()> {
        self.write_all(key, &[value.to_owned()])
    }

    /// Replaces or adds the lines for one key, leaving the rest of the file alone.
    fn write_all(&self, key: &str, values: &[String]) -> io::Result<()> {
        let old = match std::fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        let is_key = |line: &&str| split(line).is_some_and(|(k, _)| k == key);
        let at = old.lines().position(|line| is_key(&line)).unwrap_or(old.lines().count());
        let mut lines: Vec<String> = old.lines().filter(|line| !is_key(line)).map(String::from).collect();
        lines.splice(at..at, values.iter().map(|value| format!("{key} = {value}")));
        std::fs::write(&self.path, lines.join("\n") + "\n")
    }
}

/// One note for each line that isn't blank.
pub fn notes_from(text: &str) -> Vec<String> {
    text.lines().filter_map(clean).collect()
}

/// Without a "- " in front. `None` if there's nothing else.
fn clean(note: &str) -> Option<String> {
    let note = note.trim();
    let note = note.strip_prefix(['-', '*']).filter(|rest| rest.is_empty() || rest.starts_with(' ')).unwrap_or(note).trim();
    (!note.is_empty()).then(|| note.to_owned())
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
        assert_eq!(settings.overlay, [readout::default(Mode::Life)]);
        assert_eq!(settings.mode, Mode::DEFAULT);
        settings.set_mode(Mode::Life).unwrap();
        settings.set_readouts(vec![Readout::Heartbeats, Readout::FreeHours]).unwrap();
        let again = Settings::load_from(path.clone());
        assert_eq!((again.dob, again.live_data), (Some(dob), Some(false)));
        assert_eq!(again.overlay, [Readout::Heartbeats, Readout::FreeHours]);
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, "# note\ndate_of_birth = 2000-02-29\nother = 1\nlive_data = no\nmode = life\noverlay = heartbeats, free hours\n");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn notes_round_trip() {
        let path = std::env::temp_dir().join(format!("deadline-notes-{}.txt", std::process::id()));
        std::fs::write(&path, "mode = year\nnote = a = b\nother = 1\nnote = - c\nperiod_overlay = birthdays, days\n").unwrap();
        let mut settings = Settings::load_from(path.clone());
        assert_eq!(settings.notes, ["a = b", "c"]);
        // Birthdays only make sense for a life.
        assert_eq!(settings.readouts(), [Readout::Days]);
        settings.set_notes(notes_from("- one\n\n  *  two \n-three\n-\n")).unwrap();
        settings.set_note_secs(30).unwrap();
        settings.reload();
        assert_eq!((settings.notes.as_slice(), settings.note_secs), (["one", "two", "-three"].map(String::from).as_slice(), 30));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("mode = year\nnote = one\nnote = two\nnote = -three\nother = 1\n"), "{text}");
        settings.set_notes(Vec::new()).unwrap();
        settings.reload();
        assert!(settings.notes.is_empty());
        std::fs::remove_file(path).unwrap();
    }
}
