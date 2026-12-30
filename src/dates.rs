//! The days and the times of the services, read in UTC.

use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

/// The seconds of a day.
const DAY_SECONDS: u64 = 86_400;

/// A day of UTC, by the days since 1970-01-01.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Day(u32);

impl Day {
    /// The day written `2026-12-28`.
    #[must_use]
    pub fn parse(date: &str) -> Option<Self> {
        let mut date = date.split('-').map(str::parse::<i64>);
        let (Some(Ok(year)), Some(Ok(month)), Some(Ok(day)), None) =
            (date.next(), date.next(), date.next(), date.next())
        else {
            return None;
        };
        // Outside these years, a wrong date: refused rather than computed with an overflow.
        if !(1970..=9999).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day)
        {
            return None;
        }
        u32::try_from(days_from_civil(year, month, day))
            .ok()
            .map(Self)
    }

    /// The day `days` later.
    #[must_use]
    pub fn after(self, days: u32) -> Self {
        Self(self.0.saturating_add(days))
    }

    /// The day `days` earlier.
    #[must_use]
    pub fn before(self, days: u32) -> Self {
        Self(self.0.saturating_sub(days))
    }

    /// The day of `time`; the first one for a time before 1970.
    #[must_use]
    pub fn of(time: SystemTime) -> Self {
        let since = time
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default();
        Self(u32::try_from(since.as_secs() / DAY_SECONDS).unwrap_or(u32::MAX))
    }

    /// Its month, from 1 to 12, and its date in it, from 1 to 31 (Howard Hinnant's algorithm, the
    /// other way round of [`days_from_civil`]).
    #[must_use]
    pub fn month_and_date(self) -> (u32, u32) {
        let day_of_era = (self.0 % 146_097 + 719_468) % 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_from_march = (5 * day_of_year + 2) / 153;
        let date = day_of_year - (153 * month_from_march + 2) / 5 + 1;
        ((month_from_march + 2) % 12 + 1, date)
    }

    /// Its first instant.
    fn start(self) -> Duration {
        Duration::from_secs(u64::from(self.0) * DAY_SECONDS)
    }
}

/// The time of `2025-03-25T10:35:07Z` or `2026-10-23T05:30:09+00:00`, in UTC.
#[must_use]
pub fn parse_time(text: &str) -> Option<SystemTime> {
    let (date, time) = text.split_once('T')?;
    let time = time
        .strip_suffix('Z')
        .or_else(|| time.strip_suffix("+00:00"))?;
    let day = Day::parse(date)?;
    let mut time = time.split(':').map(str::parse::<u64>);
    let (Some(Ok(hours)), Some(Ok(minutes)), Some(Ok(seconds)), None) =
        (time.next(), time.next(), time.next(), time.next())
    else {
        return None;
    };
    if hours > 23 || minutes > 59 {
        return None;
    }
    let seconds = hours * 3600 + minutes * 60 + seconds.min(60);
    SystemTime::UNIX_EPOCH.checked_add(day.start() + Duration::from_secs(seconds))
}

/// The days from 1970-01-01 to a date of the Gregorian calendar (Howard Hinnant's
/// algorithm).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_from_march = (month + 9) % 12;
    let day_of_year = (153 * month_from_march + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_times_of_the_trade_site_are_read_in_utc() {
        let time = |seconds| Some(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds));

        assert_eq!(parse_time("1970-01-01T00:00:00Z"), time(0));
        assert_eq!(parse_time("2000-03-01T00:00:00Z"), time(951_868_800));
        assert_eq!(parse_time("2026-10-23T05:30:09+00:00"), time(1_792_733_409));
        assert_eq!(parse_time("2026-10-23T05:30:09+02:00"), None);
        assert_eq!(parse_time("2026-13-23T05:30:09Z"), None);
        assert_eq!(parse_time("yesterday"), None);
        assert_eq!(parse_time("9999999999999999-01-01T00:00:00Z"), None);
    }

    #[test]
    fn a_day_is_counted_from_the_first_of_january_1970() {
        assert_eq!(Day::parse("1970-01-01"), Some(Day(0)));
        // 1,798,416,000 seconds after it, by `date -u -d 2026-12-28 +%s`.
        assert_eq!(Day::parse("2026-12-28"), Some(Day(20_815)));
        for wrong in ["", "2026-12", "2026-12-32", "1969-12-31", "2026-12-28T00"] {
            assert_eq!(Day::parse(wrong), None, "{wrong:?}");
        }
    }

    #[test]
    fn a_day_gives_back_the_month_and_the_date_it_was_read_from() {
        for (text, month_and_date) in [
            ("1970-01-01", (1, 1)),
            // A leap day of a century, those around the end of February, and the ends of a year.
            ("2000-02-29", (2, 29)),
            ("2000-03-01", (3, 1)),
            ("2026-02-28", (2, 28)),
            ("2026-03-01", (3, 1)),
            ("2026-12-31", (12, 31)),
            ("2027-01-01", (1, 1)),
            ("2100-03-01", (3, 1)),
        ] {
            let day = Day::parse(text).expect("a day");
            assert_eq!(day.month_and_date(), month_and_date, "{text}");
        }
    }

    #[test]
    fn the_day_of_a_time_changes_at_midnight_utc() {
        let day = |time| Day::of(parse_time(time).expect("a time"));

        assert_eq!(Some(day("2026-12-28T00:00:00Z")), Day::parse("2026-12-28"));
        assert_eq!(Some(day("2026-12-28T23:59:59Z")), Day::parse("2026-12-28"));
        assert_eq!(
            day("2026-12-29T00:00:00Z").before(1),
            day("2026-12-28T12:00:00Z")
        );
        // The clock of the system before 1970.
        let wrong = SystemTime::UNIX_EPOCH - Duration::from_secs(1);
        assert_eq!(Day::of(wrong), Day(0));
    }
}
