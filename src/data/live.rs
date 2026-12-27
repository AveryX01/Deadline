//! Optional refresh from the WHO and World Bank public APIs, only if the user
//! agreed. The requests are the same for everyone: nothing personal is sent.
//! Anything that fails or looks wrong keeps its built-in figure.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use serde_json::Value;

use super::population::Population;
use super::survival::{SURVIVAL_AGES, Survival};
use super::{Rates, WorldData};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Status {
    Off,
    Loading,
    Live,
    /// Some requests failed, so some figures are still built in.
    Partial,
    Failed,
}

/// World and Canadian figures for one year.
#[derive(Debug)]
struct Pair<T> {
    year: i32,
    world: T,
    canada: T,
}

enum Update {
    Population(Option<Pair<Population>>),
    Survival(Option<Pair<Survival>>),
    Rates(Option<(i32, Rates)>),
}

pub struct Feed {
    updates: Option<Receiver<Update>>,
    succeeded: usize,
    failed: usize,
}

impl Feed {
    pub fn off() -> Self {
        Self { updates: None, succeeded: 0, failed: 0 }
    }

    /// Fetches in the background, calling `repaint` as each answer arrives.
    pub fn start(this_year: i32, repaint: impl Fn() + Send + Clone + 'static) -> Self {
        let (tx, rx) = mpsc::channel();
        let jobs: [fn(i32) -> Update; 3] = [
            |year| Update::Population(get(&population_url(year)).and_then(|json| parse_population(&json))),
            |year| Update::Survival(get(&survival_url(year)).and_then(|json| parse_survival(&json))),
            |year| Update::Rates(get(&rates_url(year)).and_then(|json| parse_rates(&json))),
        ];
        for job in jobs {
            let (tx, repaint) = (tx.clone(), repaint.clone());
            std::thread::spawn(move || {
                let _ = tx.send(job(this_year));
                repaint();
            });
        }
        Self { updates: Some(rx), succeeded: 0, failed: 0 }
    }

    /// Applies whatever has arrived since the last call.
    pub fn poll(&mut self, data: &mut WorldData) {
        while let Some(rx) = &self.updates {
            match rx.try_recv() {
                Ok(update) => {
                    if apply(update, data) { self.succeeded += 1 } else { self.failed += 1 }
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => self.updates = None,
            }
        }
    }

    pub fn status(&self) -> Status {
        match (&self.updates, self.succeeded, self.failed) {
            (Some(_), ..) => Status::Loading,
            (None, 0, 0) => Status::Off,
            (None, 0, _) => Status::Failed,
            (None, _, 0) => Status::Live,
            (None, ..) => Status::Partial,
        }
    }
}

fn apply(update: Update, data: &mut WorldData) -> bool {
    match update {
        Update::Population(Some(new)) => {
            data.world.population = new.world;
            data.canada.population = new.canada;
            data.population_year = new.year;
        }
        Update::Survival(Some(new)) => {
            data.world.survival = new.world;
            data.canada.survival = new.canada;
            data.survival_year = new.year;
        }
        Update::Rates(Some((year, rates))) => {
            data.rates = rates;
            data.rates_year = year;
        }
        _ => return false,
    }
    true
}

/// Uses the curl that ships with Windows 10/11, so no HTTP library is needed.
fn get(url: &str) -> Option<Value> {
    let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_default()).join("System32/curl.exe");
    let mut curl = Command::new(if system.is_file() { system } else { "curl".into() });
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        curl.creation_flags(CREATE_NO_WINDOW);
    }
    let out = curl
        .args(["--silent", "--fail", "--globoff", "--proto", "=https", "--max-time", "40", "--max-filesize", "5000000"])
        .args(["--user-agent", "Deadline", url])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    serde_json::from_slice(&out.stdout).ok()
}

// ---------------------------------------------------------------- World Bank

const WORLD_BANK: &str = "https://api.worldbank.org/v2/country";
const BIRTH_RATE: &str = "SP.DYN.CBRT.IN";
const DEATH_RATE: &str = "SP.DYN.CDRT.IN";

fn age_group(i: usize) -> String {
    if i == 16 { "80UP".into() } else { format!("{:02}{:02}", i * 5, i * 5 + 4) }
}

/// Source 40 is "Population estimates and projections", so stop at this year.
fn population_url(this_year: i32) -> String {
    let ids: Vec<String> =
        (0..17).flat_map(|i| ["FE", "MA"].map(|sex| format!("SP.POP.{}.{sex}", age_group(i)))).collect();
    format!(
        "{WORLD_BANK}/WLD;CAN/indicator/{}?source=40&format=json&per_page=1000&date={}:{this_year}",
        ids.join(";"),
        this_year - 2
    )
}

fn rates_url(this_year: i32) -> String {
    format!(
        "{WORLD_BANK}/WLD/indicator/{BIRTH_RATE};{DEATH_RATE}?source=2&format=json&per_page=100&date={}:{this_year}",
        this_year - 5
    )
}

struct Row<'a> {
    indicator: &'a str,
    country: &'a str,
    year: i32,
    value: f64,
}

/// Rows that have a value. The reply is `[page info, [rows]]`.
fn world_bank_rows(json: &Value) -> Vec<Row<'_>> {
    let rows = json.get(1).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    rows.iter()
        .filter_map(|row| {
            Some(Row {
                indicator: row["indicator"]["id"].as_str()?,
                country: row["countryiso3code"].as_str()?,
                year: row["date"].as_str()?.parse().ok()?,
                value: row["value"].as_f64()?,
            })
        })
        .collect()
}

/// Distinct years, newest first.
fn newest_first(years: impl Iterator<Item = i32>) -> Vec<i32> {
    let mut years: Vec<i32> = years.collect();
    years.sort_unstable_by(|a, b| b.cmp(a));
    years.dedup();
    years
}

fn parse_population(json: &Value) -> Option<Pair<Population>> {
    let rows = world_bank_rows(json);
    let region = |country: &str, year: i32| {
        let mut groups = [0.0; 17];
        for (i, group) in groups.iter_mut().enumerate() {
            for sex in ["FE", "MA"] {
                let id = format!("SP.POP.{}.{sex}", age_group(i));
                let row = rows.iter().find(|r| r.country == country && r.year == year && r.indicator == id)?;
                *group += row.value;
            }
        }
        groups.iter().all(|&n| n > 0.0).then_some(Population(groups))
    };
    newest_first(rows.iter().map(|r| r.year))
        .into_iter()
        .find_map(|year| Some(Pair { year, world: region("WLD", year)?, canada: region("CAN", year)? }))
}

fn parse_rates(json: &Value) -> Option<(i32, Rates)> {
    let rows = world_bank_rows(json);
    let rate = |id: &str, year: i32| {
        let row = rows.iter().find(|r| r.country == "WLD" && r.year == year && r.indicator == id)?;
        (1.0..100.0).contains(&row.value).then_some(row.value)
    };
    newest_first(rows.iter().map(|r| r.year))
        .into_iter()
        .find_map(|year| Some((year, Rates { births: rate(BIRTH_RATE, year)?, deaths: rate(DEATH_RATE, year)? })))
}

// ----------------------------------------------------------------------- WHO

/// LIFE_0000000031 is "number of people left alive at age x", out of 100,000.
fn survival_url(this_year: i32) -> String {
    format!(
        "https://ghoapi.azureedge.net/api/LIFE_0000000031?$filter=(SpatialDim%20eq%20'CAN'%20or%20SpatialDim%20eq%20\
         'GLOBAL')%20and%20Dim1%20eq%20'SEX_BTSX'%20and%20TimeDim%20ge%20{}&$select=SpatialDim,TimeDim,Dim2,NumericValue",
        this_year - 8
    )
}

/// WHO's name for the age group starting at `SURVIVAL_AGES[i]`.
fn who_age(i: usize) -> String {
    match (SURVIVAL_AGES[i] as u32, SURVIVAL_AGES.get(i + 1)) {
        (0, _) => "AGEGROUP_YEARS00-01".into(),
        (from, Some(&next)) => format!("AGEGROUP_YEARS{from:02}-{:02}", next as u32 - 1),
        (from, None) => format!("AGEGROUP_YEARS{from}PLUS"),
    }
}

fn parse_survival(json: &Value) -> Option<Pair<Survival>> {
    let rows = json["value"].as_array()?;
    let region = |place: &str, year: i32| {
        let mut alive = [0.0; 19];
        for (i, slot) in alive.iter_mut().enumerate() {
            let age = who_age(i);
            *slot = rows
                .iter()
                .find(|r| r["SpatialDim"] == place && r["TimeDim"] == year && r["Dim2"] == age.as_str())?["NumericValue"]
                .as_f64()?;
        }
        // Must start at 100,000 and only ever fall.
        let sane = alive[0] == 100_000.0 && alive[18] > 0.0 && alive.windows(2).all(|w| w[1] <= w[0]);
        sane.then_some(Survival(alive))
    };
    newest_first(rows.iter().filter_map(|r| r["TimeDim"].as_i64()).map(|y| y as i32))
        .into_iter()
        .find_map(|year| Some(Pair { year, world: region("GLOBAL", year)?, canada: region("CAN", year)? }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn bank_row(id: &str, country: &str, year: i32, value: Value) -> Value {
        json!({"indicator": {"id": id}, "countryiso3code": country, "date": year.to_string(), "value": value})
    }

    #[test]
    fn population_uses_newest_complete_year() {
        let mut rows = vec![bank_row("SP.POP.0004.FE", "WLD", 2026, json!(5))];
        for country in ["WLD", "CAN"] {
            for i in 0..17 {
                for sex in ["FE", "MA"] {
                    rows.push(bank_row(&format!("SP.POP.{}.{sex}", age_group(i)), country, 2025, json!(i + 1)));
                }
            }
        }
        let new = parse_population(&json!([{}, rows])).unwrap();
        assert_eq!((new.year, new.world.0[0], new.canada.0[16]), (2025, 2.0, 34.0));
    }

    #[test]
    fn rates_skip_empty_years() {
        let rows = json!([{}, [
            bank_row(BIRTH_RATE, "WLD", 2025, Value::Null),
            bank_row(BIRTH_RATE, "WLD", 2024, json!(16.0)),
            bank_row(DEATH_RATE, "WLD", 2024, json!(7.5)),
        ]]);
        assert_eq!(parse_rates(&rows), Some((2024, Rates { births: 16.0, deaths: 7.5 })));
    }

    #[test]
    fn survival_rejects_nonsense() {
        let table = |step: f64| {
            let rows: Vec<Value> = ["GLOBAL", "CAN"]
                .iter()
                .flat_map(|place| {
                    (0..19).map(move |i| {
                        json!({"SpatialDim": place, "TimeDim": 2024, "Dim2": who_age(i),
                               "NumericValue": 100_000.0 - step * i as f64})
                    })
                })
                .collect();
            json!({ "value": rows })
        };
        assert_eq!(parse_survival(&table(1000.0)).unwrap().year, 2024);
        assert!(parse_survival(&table(-1000.0)).is_none());
        assert!(parse_survival(&json!({"error": "down"})).is_none());
        assert!(parse_population(&json!([{"message": []}])).is_none());
    }

    /// Talks to the real servers: `cargo test -- --ignored`
    #[test]
    #[ignore]
    fn real_servers() {
        let mut data = WorldData::built_in();
        let mut feed = Feed::start(2026, || {});
        while feed.status() == Status::Loading {
            feed.poll(&mut data);
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        println!("{data:#?}");
        assert_eq!(feed.status(), Status::Live);
        assert!(data.world.population.total() > 8.0e9);
        assert!(data.canada.population.total() > 3.5e7);
    }
}
