//! Where every number comes from, as shown by the "?". `[text](url)` is a link.

use crate::data::WorldData;

pub fn list(data: &WorldData) -> Vec<(&'static str, String)> {
    vec![
        (
            "Time left",
            "Counts down to your 80th birthday. Average life expectancy at birth is 82.2 years in Canada \
             ([Statistics Canada, 2024](https://www150.statcan.gc.ca/n1/daily-quotidien/260113/dq260113b-eng.htm)) and 79.3 in the US \
             ([CDC, 2025](https://www.cdc.gov/nchs/products/databriefs/db581.htm))."
                .into(),
        ),
        (
            "Heartbeats",
            "Average resting pulse by age: 129 bpm as a baby, 96 at age 5, 78 in the early teens, about 72.5 as an \
             adult ([CDC, 1999-2008](https://www.cdc.gov/nchs/data/nhsr/nhsr041.pdf)). Moving around raises it, so your real count is likely higher."
                .into(),
        ),
        (
            "Sleep",
            "Adults: 7.9 hours a night, 8.1 from age 65 \
             ([Statistics Canada, 2020 survey](https://www150.statcan.gc.ca/n1/pub/82-003-x/2022003/article/00001-eng.htm)). Under 18: the middle of the \
             range recommended by the [Canadian 24-Hour Movement Guidelines](https://csepguidelines.ca/)."
                .into(),
        ),
        (
            "Work, chores and free time",
            "How Canadians of each age split their waking day \
             ([Statistics Canada, Time Use Survey 2022](https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=4510010401)), averaged \
             over weekdays and weekends, working or not. The survey starts at 15, so earlier waking time counts as \
             childhood."
                .into(),
        ),
        (
            "People alive",
            format!(
                "World and Canadian population by five-year age group \
                 ([World Bank, {}](https://databank.worldbank.org/source/population-estimates-and-projections)). Your spot inside a group is \
                 estimated, and ages past 80 are rougher.",
                data.population_year
            ),
        ),
        (
            "The odds",
            format!(
                "[WHO life tables for {}]\
                 (https://www.who.int/data/gho/data/indicators/indicator-details/GHO/gho-ghe-life-tables). They follow an imaginary group living with that year's death rates at every \
                 age, so they don't track the real people born in your year.",
                data.survival_year
            ),
        ),
        (
            "Births and deaths",
            format!(
                "World rates per 1,000 people (World Bank, {0}: [births](https://data.worldbank.org/indicator/SP.DYN.CBRT.IN), \
                 [deaths](https://data.worldbank.org/indicator/SP.DYN.CDRT.IN)), counted from when you opened the app. An average \
                 pace, not a real-time feed.",
                data.rates_year
            ),
        ),
        (
            "Children in the past",
            "[Our World in Data](https://ourworldindata.org/child-mortality-in-the-past): across historical societies, around half of all children died before the end of \
             puberty."
                .into(),
        ),
    ]
}
