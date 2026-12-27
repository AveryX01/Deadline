//! World and Canadian figures: built in, or refreshed from the internet by `live`.

pub mod live;
pub mod population;
pub mod survival;

use population::Population;
use survival::Survival;

/// Everything known about one place.
#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub population: Population,
    pub survival: Survival,
}

/// World births and deaths per 1,000 people a year.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rates {
    pub births: f64,
    pub deaths: f64,
}

#[derive(Clone, Debug)]
pub struct WorldData {
    pub world: Region,
    pub canada: Region,
    pub rates: Rates,
    pub population_year: i32,
    pub survival_year: i32,
    pub rates_year: i32,
}

impl WorldData {
    pub fn built_in() -> Self {
        Self {
            world: Region { population: population::WORLD, survival: survival::WORLD },
            canada: Region { population: population::CANADA, survival: survival::CANADA },
            rates: Rates { births: 16.27, deaths: 7.55 },
            population_year: 2025,
            survival_year: 2023,
            rates_year: 2024,
        }
    }

    pub fn births_per_sec(&self) -> f64 {
        self.per_sec(self.rates.births)
    }

    pub fn deaths_per_sec(&self) -> f64 {
        self.per_sec(self.rates.deaths)
    }

    fn per_sec(&self, per_thousand: f64) -> f64 {
        per_thousand / 1000.0 * self.world.population.total() / (365.25 * 86_400.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_pace() {
        let data = WorldData::built_in();
        assert!((4.0..4.5).contains(&data.births_per_sec()));
        assert!((1.8..2.1).contains(&data.deaths_per_sec()));
    }
}
