//! How many people live to each age, at one year's death rates.

/// Past the last age, the yearly risk of dying is assumed to keep growing by
/// about 10% a year of age, which is close to how it behaves in old age.
const RISK_GROWTH: f64 = 0.1;

/// Ages the WHO life tables are given at.
pub const SURVIVAL_AGES: [f64; 19] =
    [0.0, 1.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0, 55.0, 60.0, 65.0, 70.0, 75.0, 80.0, 85.0];

/// Of 100,000 births, how many reach each age in `SURVIVAL_AGES`.
#[derive(Clone, Copy, Debug)]
pub struct Survival(pub [f64; 19]);

/// WHO life tables, 2023.
pub const WORLD: Survival = Survival([
    100_000.0, 97_202.0, 96_253.0, 95_916.0, 95_650.0, 95_212.0, 94_595.0, 93_940.0, 93_149.0, 92_160.0, 90_850.0,
    89_096.0, 86_497.0, 82_994.0, 77_805.0, 70_898.0, 61_204.0, 48_867.0, 32_764.0,
]);
pub const CANADA: Survival = Survival([
    100_000.0, 99_544.0, 99_458.0, 99_410.0, 99_346.0, 99_157.0, 98_850.0, 98_418.0, 97_872.0, 97_205.0, 96_425.0,
    95_413.0, 93_934.0, 91_714.0, 88_406.0, 83_566.0, 76_631.0, 66_475.0, 51_980.0,
]);

impl Survival {
    /// Fraction of people who live to `age`.
    pub fn reach(&self, age: f64) -> f64 {
        let last = self.0.len() - 1;
        let alive = match SURVIVAL_AGES.iter().position(|&a| a > age) {
            Some(i) => {
                let t = (age - SURVIVAL_AGES[i - 1]) / (SURVIVAL_AGES[i] - SURVIVAL_AGES[i - 1]);
                self.0[i - 1] + (self.0[i] - self.0[i - 1]) * t
            }
            None => self.0[last] * (-self.tail_risk(age)).exp(),
        };
        alive / 100_000.0
    }

    /// Total risk from the last known age up to `age`, starting from the risk
    /// seen in the last known interval.
    fn tail_risk(&self, age: f64) -> f64 {
        let last = self.0.len() - 1;
        let (from, to) = (SURVIVAL_AGES[last - 1], SURVIVAL_AGES[last]);
        let yearly = (self.0[last - 1] / self.0[last]).ln() / (to - from);
        let grown = |age: f64| (RISK_GROWTH * (age - (from + to) / 2.0)).exp();
        yearly / RISK_GROWTH * (grown(age) - grown(to))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reach() {
        assert_eq!(WORLD.reach(0.0), 1.0);
        assert!((WORLD.reach(30.0) - 0.9394).abs() < 1e-9);
        assert!((CANADA.reach(82.5) - 0.592275).abs() < 1e-9);
        assert!((CANADA.reach(85.0) - 0.5198).abs() < 1e-9);
        assert!((0.01..0.1).contains(&CANADA.reach(100.0)));
        assert!(WORLD.reach(110.0) < 0.001);
    }
}
