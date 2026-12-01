//! Time helpers. Times are unix seconds (`i64`) inside core logic and ISO-8601
//! UTC strings in the database and at the frontend boundary. No date crate.

const SECS_PER_DAY: i64 = 86_400;

/// Formats unix seconds as `YYYY-MM-DDTHH:MM:SS.000Z`, the stored ISO form.
pub fn iso_from_unix(secs: i64) -> String {
    let days = secs.div_euclid(SECS_PER_DAY);
    let rem = secs.rem_euclid(SECS_PER_DAY);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.000Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Days since 1970-01-01 to a proleptic Gregorian date (Howard Hinnant's algorithm).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// The owner's local day number for `t`, given their UTC offset in seconds.
pub fn local_day(t: i64, utc_offset_secs: i32) -> i64 {
    (t + i64::from(utc_offset_secs)).div_euclid(SECS_PER_DAY)
}

/// The first second after the local day that contains `t`, as unix seconds.
pub fn end_of_local_day(t: i64, utc_offset_secs: i32) -> i64 {
    (local_day(t, utc_offset_secs) + 1) * SECS_PER_DAY - i64::from(utc_offset_secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_known_instants() {
        assert_eq!(iso_from_unix(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso_from_unix(951_782_400), "2000-02-29T00:00:00.000Z");
        assert_eq!(iso_from_unix(1_794_066_910), "2026-11-07T15:55:10.000Z");
        assert_eq!(iso_from_unix(-1), "1969-12-31T23:59:59.000Z");
    }

    #[test]
    fn local_day_boundary_follows_the_offset() {
        let midnight_utc = 20_000 * SECS_PER_DAY;
        // UTC+5:30: 18:30 UTC is local midnight.
        let ist: i32 = 19_800;
        let shift = i64::from(ist);
        assert_eq!(local_day(midnight_utc - shift - 1, ist), 19_999);
        assert_eq!(local_day(midnight_utc - shift, ist), 20_000);
        // UTC-8: 08:00 UTC is local midnight.
        let pst = -28_800;
        assert_eq!(local_day(midnight_utc + 28_799, pst), 19_999);
        assert_eq!(local_day(midnight_utc + 28_800, pst), 20_000);
    }

    #[test]
    fn end_of_local_day_is_the_next_local_midnight() {
        let ist = 19_800;
        let t = 20_000 * SECS_PER_DAY; // 05:30 local on day 20000
        let end = end_of_local_day(t, ist);
        assert_eq!(end, 20_001 * SECS_PER_DAY - i64::from(ist));
        assert_eq!(local_day(end - 1, ist), local_day(t, ist));
        assert_eq!(local_day(end, ist), local_day(t, ist) + 1);
    }
}
