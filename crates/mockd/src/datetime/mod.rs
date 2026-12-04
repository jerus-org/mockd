//!
//! Provides 14 functions to return mock date and time data.
//!
//! # Examples
//!
//! ```rust
//! use mockd::datetime;
//!
//!     let data = datetime::month(); // month: 10
//!     let data = datetime::day(); // day: 10
//!     let data = datetime::week_day(); // week_day: 6
//!     let data = datetime::year(); // year: 1986
//!     let data = datetime::hour(); // hour: 10
//!     let data = datetime::minute(); // minute: 10
//!     let data = datetime::second(); // second: 10
//!     let data = datetime::nanosecond(); // nanosecond: 959678991
//!     let data = datetime::timezone(); // timezone: SA Pacific Standard Time
//!     let data = datetime::timezone_full(); // timezone_full: (UTC-04:00) Atlantic Time    (Canada)
//!     let data = datetime::timezone_abv(); // timezone_abv: BST
//!     let data = datetime::timezone_offset(); // timezone_offset: 13
//!     let data = datetime::date_range(
//!                 "2005-04-23T19:30:12Z".to_string(),
//!                 "2019-10-02T19:30:12Z".to_string()); // date_range: 1979-01-06T23:03:10.918301212Z
//!     let data = datetime::date(); // date: 1979-01-06T23:03:10.918301212Z
//! ```
//!
//! # Upgrading from chrono
//!
//! [`date`] and [`date_range`] return [`Timestamp`] (`jiff::Timestamp`) instead
//! of `chrono::DateTime<Utc>`, and mockd no longer depends on `chrono`. The
//! chrono calls map as follows:
//!
//! | chrono | jiff |
//! |---|---|
//! | `date.to_rfc3339()` | `date.to_string()` |
//! | `date.timestamp()` | `date.as_second()` |
//! | `date.timestamp_subsec_nanos()` | `date.subsec_nanosecond()` |
//! | `date.year()` | `jiff::tz::TimeZone::UTC.to_datetime(date).year()` |
//!
//! ```rust
//! use mockd::datetime;
//!
//! let date = datetime::date();
//! let text = date.to_string(); // RFC 3339, e.g. 1979-01-06T23:03:10.918301212Z
//! let secs = date.as_second(); // chrono: date.timestamp()
//! let nanos = date.subsec_nanosecond(); // chrono: date.timestamp_subsec_nanos()
//! let year = jiff::tz::TimeZone::UTC.to_datetime(date).year(); // chrono: date.year()
//!
//! assert!(text.ends_with('Z') && year >= 1970);
//! assert!(secs >= 0 && (0..1_000_000_000).contains(&nanos));
//! ```
//!
//! `Display` prints RFC 3339 instead of `1979-01-06 23:03:10.918301212 UTC`. The
//! `min` and `max` arguments of [`date_range`] are still RFC 3339 strings, now
//! parsed by jiff, which also accepts a few forms chrono rejected. Ranges that
//! end before 1970 now return dates inside the range. Add `jiff` to your own
//! dependencies only if you need more than the re-exported [`Timestamp`].
//!
//! # Feature
//!
//! Requires the "datetime" feature.
//!

use crate::misc;
/// The instant type returned by [`date`] and [`date_range`], re-exported from
/// `jiff` so callers need no matching dependency. A `jiff` major version bump
/// is a breaking change for this crate.
pub use jiff::Timestamp;

pub(crate) mod data;

/// Generate a random month.
///
/// Returns a month by number as a string.
/// Values range from 1-12
///
/// # Example
///
/// ```rust
/// let month = mockd::datetime::month();
///
/// println!("Month: {}", month);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn month() -> String {
    misc::random::<i8>(1, 12).to_string()
}

/// Generate a random day.
///
/// A returns a valid number for a day (in any month) as a string.
/// Values range from 1-28.
///
/// # Example
///
/// ```rust
/// let day = mockd::datetime::day();
///
/// println!("Day: {}", day);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn day() -> String {
    misc::random::<i8>(1, 28).to_string()
}

/// Generate a random week day.
///
/// A returns a valid number for a week day as a string.
/// Values range from 0-6.
///
/// # Example
///
/// ```rust
/// let day = mockd::datetime::day();
///
/// println!("Day: {}", day);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn week_day() -> String {
    misc::random::<i8>(0, 6).to_string()
}

/// Generate a random year.
///
/// A returns a valid number for a year as a string.
/// Values range from 1980 to the current year..
///
/// # Example
///
/// ```rust
/// let year = mockd::datetime::year();
///
/// println!("Year: {}", year);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn year() -> String {
    misc::random::<i32>(1980, misc::current_year()).to_string()
}

/// Generate a random hour.
///
/// A returns a valid number for an hour as a string.
/// Values range from 0-23.
///
/// # Example
///
/// ```rust
/// let hour = mockd::datetime::hour();
///
/// println!("Hour: {}", hour);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn hour() -> String {
    misc::random::<i8>(0, 23).to_string()
}

/// Generate a random minute.
///
/// A returns a valid number for a minute as a string.
/// Values range from 0-59.
///
/// # Example
///
/// ```rust
/// let minute = mockd::datetime::minute();
///
/// println!("Minute: {}", minute);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn minute() -> String {
    misc::random::<i8>(0, 59).to_string()
}

/// Generate a random second.
///
/// A returns a valid number for a second as a string.
/// Values range from 0-59.
///
/// # Example
///
/// ```rust
/// let second = mockd::datetime::second();
///
/// println!("Second: {}", second);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn second() -> String {
    misc::random::<i8>(0, 59).to_string()
}

/// Generate a random nanosecond.
///
/// A returns a valid number for a nanosecond as a string.
/// Values range from 0-999999999.
///
/// # Example
///
/// ```rust
/// let nanosecond = mockd::datetime::nanosecond();
///
/// println!("Nanosecond: {}", nanosecond);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn nanosecond() -> String {
    misc::random::<i64>(0, 999_999_999).to_string()
}

/// Generate a random timezone name.
///
/// A returns a timezone name.
/// Sample values:
/// * Mountain Standard Time
/// * Central Standard Time (Mexico)
///
/// # Example
///
/// ```rust
/// let timezone = mockd::datetime::timezone();
///
/// println!("Timezone: {}", timezone);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn timezone() -> String {
    misc::random_data(data::TEXT).to_string()
}

/// Generate a random full timezone description.
///
/// A returns a full timezone description.
/// Sample values:
/// * (UTC-07:00) Mountain Time (US & Canada)
/// * (UTC-06:00) Guadalajara, Mexico City, Monterrey
/// * (UTC-04:00) Georgetown, La Paz, Manaus, San Juan
///
/// # Example
///
/// ```rust
/// let timezone_full = mockd::datetime::timezone_full();
///
/// println!("Full timezone description: {}", timezone_full);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn timezone_full() -> String {
    misc::random_data(data::FULL).to_string()
}

/// Generate a random timezone abbreviation.
///
/// A returns a timezone abbreviation.
/// Sample values:
/// * MDT
/// * CCST
/// * GDT
///
/// # Example
///
/// ```rust
/// let timezone_abr = mockd::datetime::timezone_abv();
///
/// println!("Timezone abbreviation: {}", timezone_abr);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn timezone_abv() -> String {
    misc::random_data(data::ABR).to_string()
}

/// Generate a random timezone offset.
///
/// A returns a timezone offset as a string.
/// Sample values:
/// * -8
/// * -2.5
/// * 3
/// * 9.5
///
/// # Example
///
/// ```rust
/// let timezone_offset = mockd::datetime::timezone_offset();
///
/// println!("Timezone offset: {}", timezone_offset);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn timezone_offset() -> String {
    misc::random_data(data::OFFSET).to_string()
}

/// Generate a random date from within a range.
///
/// # Example
///
/// ```rust
/// let random_date = mockd::datetime::date_range(
///                     "2005-04-23T19:30:12Z".to_string(),
///                     "2019-10-12T19:30:12Z".to_string());
///
/// println!("Random date from range: {}",random_date);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn date_range(min: String, max: String) -> Timestamp {
    sample_between(min.parse().unwrap(), max.parse().unwrap())
}

/// A random instant from `min` up to ten seconds before `max`.
fn sample_between(min: Timestamp, max: Timestamp) -> Timestamp {
    let (lo, hi) = range_bounds(min, max);
    Timestamp::from_nanosecond(i128::from(misc::random(lo, hi))).unwrap()
}

/// Inclusive nanosecond bounds sampled by `date_range`; the upper bound stops
/// ten seconds short of `max`.
fn range_bounds(min: Timestamp, max: Timestamp) -> (i64, i64) {
    let min_nano = clamped_nanos(min, i64::MIN);
    let max_nano = clamped_nanos(max, i64::MAX);
    (min_nano, max_nano - 10_000_000_000)
}

/// Nanoseconds since the epoch, or `fallback` when outside the `i64` range.
fn clamped_nanos(ts: Timestamp, fallback: i64) -> i64 {
    i64::try_from(ts.as_nanosecond()).unwrap_or(fallback)
}

/// Generate a random date.
///
/// # Example
///
/// ```rust
/// let random_date = mockd::datetime::date();
///
/// println!("Random date from range: {}",random_date);
/// ```
///
/// # Feature
///
/// Requires the "datetime" feature.
///
pub fn date() -> Timestamp {
    sample_between(
        "1970-01-01T16:39:57-08:00".parse().unwrap(),
        Timestamp::now(),
    )
}

#[cfg(test)]
mod tests {
    use crate::datetime;
    use crate::testify::exec_mes;

    #[test]
    fn year_is_between_1980_and_current_year() {
        for _ in 0..200 {
            let year: i32 = datetime::year().parse().unwrap();
            assert!(
                (1980..=crate::misc::current_year()).contains(&year),
                "{year}"
            );
        }
    }

    #[test]
    fn timezone() {
        exec_mes("datetime::timezone", datetime::timezone);
    }

    #[test]
    fn timezone_full() {
        exec_mes("datetime::timezone_full", datetime::timezone_full);
    }

    #[test]
    fn timezone_abv() {
        exec_mes("datetime::timezone_abv", datetime::timezone_abv);
    }

    #[test]
    fn timezone_offset() {
        exec_mes("datetime::timezone_offset", datetime::timezone_offset);
    }

    const MIN: i64 = 1_114_284_612; // 2005-04-23T19:30:12Z
    const MAX: i64 = 1_570_908_612; // 2019-10-12T19:30:12Z
    const MARGIN: i64 = 10; // date_range stops this many seconds short of max

    fn secs(ts: datetime::Timestamp) -> i64 {
        ts.as_second()
    }

    fn bounds(min: &str, max: &str) -> (i64, i64) {
        super::range_bounds(min.parse().unwrap(), max.parse().unwrap())
    }

    #[test]
    fn date() {
        let data1 = datetime::date();
        let data2 = datetime::date();
        assert_ne!(data1, data2);
    }

    #[test]
    fn range_bounds_stop_ten_seconds_short_of_max() {
        let (lo, hi) = bounds("2005-04-23T19:30:12Z", "2019-10-12T19:30:12Z");
        assert_eq!(lo, MIN * 1_000_000_000);
        assert_eq!(hi, (MAX - MARGIN) * 1_000_000_000);
    }

    #[test]
    fn range_bounds_clamp_outside_the_i64_nanosecond_range() {
        // Year 1500 and year 3000 do not fit in i64 nanoseconds.
        let (lo, hi) = bounds("1500-01-01T00:00:00Z", "3000-01-01T00:00:00Z");
        assert_eq!(lo, i64::MIN);
        assert_eq!(hi, i64::MAX - 10_000_000_000);
    }

    #[test]
    fn range_bounds_accept_offsets_and_fractional_seconds() {
        let z = bounds("2005-04-23T19:30:12Z", "2019-10-12T19:30:12Z");
        assert_eq!(
            z,
            bounds("2005-04-23T11:30:12-08:00", "2019-10-12T19:30:12.000Z")
        );
        let frac = bounds("2005-04-23T19:30:12.5Z", "2019-10-12T19:30:12Z");
        assert_eq!(frac.0, z.0 + 500_000_000);
    }

    #[test]
    fn date_range_is_within_bounds() {
        for _ in 0..200 {
            let d = datetime::date_range(
                "2005-04-23T19:30:12Z".to_string(),
                "2019-10-12T19:30:12Z".to_string(),
            );
            assert!((MIN..MAX - MARGIN).contains(&secs(d)), "{d}");
        }
    }

    #[test]
    fn date_range_honours_offsets() {
        // 2005-04-23T11:30:12-08:00 is 2005-04-23T19:30:12Z.
        for _ in 0..50 {
            let d = datetime::date_range(
                "2005-04-23T11:30:12-08:00".to_string(),
                "2019-10-12T19:30:12Z".to_string(),
            );
            assert!((MIN..MAX - MARGIN).contains(&secs(d)), "{d}");
        }
    }

    #[test]
    fn date_range_before_the_epoch() {
        // 1960-01-01T00:00:00Z .. 1969-12-31T00:00:00Z
        for _ in 0..200 {
            let d = datetime::date_range(
                "1960-01-01T00:00:00Z".to_string(),
                "1969-12-31T00:00:00Z".to_string(),
            );
            assert!((-315_619_200..-86_400 - MARGIN).contains(&secs(d)), "{d}");
        }
    }

    #[test]
    fn date_is_between_1970_and_now() {
        // 1970-01-01T16:39:57-08:00 is 1970-01-02T00:39:57Z.
        let start = 88_797;
        for _ in 0..200 {
            let before = datetime::Timestamp::now().as_second();
            let d = datetime::date();
            let after = datetime::Timestamp::now().as_second();
            assert!(secs(d) >= start && secs(d) <= after, "{d} {before}");
        }
    }

    #[test]
    fn date_displays_as_rfc3339_utc() {
        let s = datetime::date().to_string();
        assert!(s.ends_with('Z') && s.contains('T'), "{s}");
    }

    #[test]
    #[should_panic(expected = "failed to parse")]
    fn date_range_rejects_invalid_input() {
        let _ = datetime::date_range("not a date".to_string(), "2019-10-12T19:30:12Z".to_string());
    }
}
