//! How many people are alive at each age.

/// Past 80, numbers are assumed to shrink by a factor of e every this many years.
const TAIL_YEARS: f64 = 6.0;

/// People alive by five-year age group; the last one is 80 and over.
#[derive(Clone, Copy, Debug)]
pub struct Population(pub [f64; 17]);

/// World Bank, 2025.
pub const WORLD: Population = Population([
    642_688_590.0, 676_010_387.0, 686_608_838.0, 657_990_303.0, 623_054_636.0, 601_377_217.0, 598_295_134.0,
    598_719_212.0, 542_801_151.0, 481_762_170.0, 462_420_223.0, 424_320_398.0, 364_772_705.0, 293_437_857.0,
    235_400_572.0, 157_766_202.0, 167_999_413.0,
]);
pub const CANADA: Population = Population([
    1_963_749.0, 2_086_061.0, 2_189_735.0, 2_287_204.0, 2_521_453.0, 2_900_567.0, 2_992_574.0, 2_934_441.0,
    2_839_309.0, 2_626_050.0, 2_514_433.0, 2_558_654.0, 2_798_643.0, 2_565_504.0, 2_125_858.0, 1_669_597.0,
    2_077_820.0,
]);

impl Population {
    pub fn total(&self) -> f64 {
        self.0.iter().sum()
    }

    pub fn younger_than(&self, age: f64) -> f64 {
        let open = self.0.len() - 1;
        self.0
            .iter()
            .enumerate()
            .map(|(i, &people)| {
                let into = (age - i as f64 * 5.0).max(0.0);
                people * if i == open { 1.0 - (-into / TAIL_YEARS).exp() } else { (into / 5.0).min(1.0) }
            })
            .sum()
    }

    pub fn median_age(&self) -> f64 {
        let (mut low, mut high) = (0.0, 120.0);
        for _ in 0..40 {
            let mid = (low + high) / 2.0;
            if self.younger_than(mid) < self.total() / 2.0 { low = mid } else { high = mid }
        }
        low
    }

    /// Index of the age group containing `age`.
    pub fn group(&self, age: f64) -> usize {
        ((age / 5.0) as usize).min(self.0.len() - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        assert!((WORLD.total() - 8.216e9).abs() < 2e6);
        assert_eq!(WORLD.younger_than(0.0), 0.0);
        assert!((WORLD.younger_than(7.5) - (642_688_590.0 + 676_010_387.0 / 2.0)).abs() < 1.0);
        assert!(WORLD.younger_than(120.0) < WORLD.total());
    }

    #[test]
    fn medians() {
        assert!((31.0..33.0).contains(&WORLD.median_age()));
        assert!((40.0..43.0).contains(&CANADA.median_age()));
    }
}
