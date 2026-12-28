//! Numbers as text.

pub fn plural(n: i64, unit: &str) -> String {
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

/// 1234567 -> "1,234,567"
pub fn group_digits(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// 4123456789 -> "4.1 billion"
pub fn people(n: f64) -> String {
    if n >= 999.5e6 {
        format!("{:.1} billion", n / 1e9)
    } else if n >= 1e6 {
        format!("{:.0} million", n / 1e6)
    } else {
        group_digits(n as u64)
    }
}

pub fn percent(part: f64) -> String {
    format!("{:.0}%", part * 100.0)
}

/// One decimal, for small shares.
pub fn percent_fine(part: f64) -> String {
    format!("{:.1}%", part * 100.0)
}

/// One decimal, rounded down so it only says 100% once it's over.
pub fn percent_gone(part: f64) -> String {
    format!("{:.1}%", (part * 1000.0).floor() / 10.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(group_digits(0), "0");
        assert_eq!(group_digits(999), "999");
        assert_eq!(group_digits(1234567), "1,234,567");
        assert_eq!(people(4_123_456_789.0), "4.1 billion");
        assert_eq!(people(120_400_000.0), "120 million");
        assert_eq!(plural(1, "day"), "1 day");
        assert_eq!((percent_gone(0.2619), percent_gone(0.9999)), ("26.1%".into(), "99.9%".into()));
    }
}
