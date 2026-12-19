//! Calendar dates as day numbers (days since 1970-01-01), with no time zone:
//! a review counts for the day the device's clock shows, which for me is
//! Vietnam time.

/// Day number of a "YYYY-MM-DD" date, or of the date part of an ISO time
/// ("2026-12-13T19:30:00+07:00": the local date as written).
pub fn parse(text: &str) -> Option<i64> {
    let date = text.get(..10)?;
    let mut parts = date.split('-');
    let year: i64 = parts.next()?.parse().ok()?;
    let month: i64 = parts.next()?.parse().ok()?;
    let day: i64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) || date.as_bytes()[4] != b'-' {
        return None;
    }
    if day > days_in_month(year, month) {
        return None;
    }
    Some(days_from_civil(year, month, day))
}

/// "YYYY-MM-DD" of a day number.
pub fn format(days: i64) -> String {
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 31,
    }
}

// Howard Hinnant's algorithms, for the proleptic Gregorian calendar.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_round_trip() {
        assert_eq!(parse("1970-01-01"), Some(0));
        assert_eq!(parse("2026-12-13"), Some(20_800));
        assert_eq!(parse("2026-12-13T23:59:00+07:00"), Some(20_800), "the local date as written");
        assert_eq!(format(20_800), "2026-12-13");
        for day in [-1000, 0, 59, 60, 11_016, 20_800, 30_000] {
            assert_eq!(parse(&format(day)), Some(day));
        }
        assert_eq!(parse("2028-02-29").map(format).as_deref(), Some("2028-02-29"));
        for bad in ["2027-02-29", "2026-13-01", "2026-00-10", "2026-1-1", "13/12/2026", ""] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}
