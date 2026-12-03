//! UTC timestamp formatting for `--json` output. Uses only the standard
//! library, so the CLI carries no date-time dependency.

/// Format seconds since the Unix epoch as RFC 3339 in UTC, e.g.
/// `2026-12-31T23:59:59+00:00`. Returns `None` outside years 0000–9999,
/// where RFC 3339's four-digit year cannot represent the date.
pub fn rfc3339_utc(unix_secs: i64) -> Option<String> {
    let days = unix_secs.div_euclid(86_400);
    let secs_of_day = unix_secs.rem_euclid(86_400);

    // Days since 1970-01-01 to a proleptic Gregorian date (the
    // `civil_from_days` algorithm): shift the epoch to 0000-03-01 so a leap
    // day is the last day of its year, then work in 400-year eras of
    // 146 097 days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153; // 0 = March … 11 = February
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);

    if !(0..=9999).contains(&year) {
        return None;
    }
    Some(format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}+00:00",
        secs_of_day / 3_600,
        secs_of_day % 3_600 / 60,
        secs_of_day % 60,
    ))
}

#[cfg(test)]
mod tests {
    use super::rfc3339_utc;

    // Expected values produced independently with `date -u -r <secs>`.
    #[test]
    fn formats_known_instants() {
        let cases: [(i64, &str); 6] = [
            (0, "1970-01-01T00:00:00+00:00"),
            (951_782_400, "2000-02-29T00:00:00+00:00"),
            (1_709_251_199, "2024-02-29T23:59:59+00:00"),
            (1_798_761_599, "2026-12-31T23:59:59+00:00"),
            (4_102_444_800, "2100-01-01T00:00:00+00:00"),
            (253_402_300_799, "9999-12-31T23:59:59+00:00"),
        ];
        for (secs, want) in cases {
            assert_eq!(rfc3339_utc(secs).as_deref(), Some(want), "secs={secs}");
        }
    }

    #[test]
    fn formats_instants_before_the_epoch() {
        assert_eq!(
            rfc3339_utc(-1).as_deref(),
            Some("1969-12-31T23:59:59+00:00")
        );
        assert_eq!(
            rfc3339_utc(-86_400).as_deref(),
            Some("1969-12-31T00:00:00+00:00")
        );
    }

    #[test]
    fn rejects_years_outside_four_digits() {
        assert_eq!(rfc3339_utc(253_402_300_800), None); // 10000-01-01
        assert_eq!(rfc3339_utc(i64::MAX), None);
        assert_eq!(rfc3339_utc(i64::MIN), None);
    }
}
