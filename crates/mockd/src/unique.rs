//!
//! Provides 2 functions to return mock unique data.
//!
//! # Examples
//!
//! ```rust
//! use mockd::unique;
//!
//!     let data = unique::uuid_v1(); // uuid_v1: 13be40a6-1dd2-11b2-802a-010203040506
//!     let data = unique::uuid_v4(); // uuid_v4: a474961e-936a-4897-966a-15fcff7bbc87
//! ```
//!
//! # Feature
//!
//! Requires the "unique" feature.
//!

use std::time::{Duration, SystemTime, UNIX_EPOCH};
use uuid::{ContextV1, Timestamp, Uuid};

/// Generate a v1 uuid.
///
/// # Example
///
/// ```rust
/// let uuid = mockd::unique::uuid_v1();
///
/// println!("Uuid: {}", uuid);
/// ```
///
/// # Feature
///
/// Requires the "unique" feature.
///
pub fn uuid_v1() -> String {
    let context = ContextV1::new(42);
    // A clock set before 1970 deliberately falls back to zero.
    let (secs, nanos) = v1_clock_parts(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default(),
    );
    let ts = Timestamp::from_unix(context, secs, nanos);
    let uuid = Uuid::new_v1(ts, &[1, 2, 3, 4, 5, 6]);
    uuid.to_string()
}

/// Second-of-minute and sub-second nanoseconds used to seed a v1 uuid.
fn v1_clock_parts(since_epoch: Duration) -> (u64, u32) {
    (since_epoch.as_secs() % 60, since_epoch.subsec_nanos())
}

/// Generate a v4 uuid.
///
/// # Example
///
/// ```rust
/// let uuid = mockd::unique::uuid_v4();
///
/// println!("Uuid: {}", uuid);
/// ```
///
/// # Feature
///
/// Requires the "unique" feature.
///
pub fn uuid_v4() -> String {
    Uuid::new_v4().to_string()
}

#[cfg(test)]
mod tests {
    use crate::testify::exec_mes;
    use crate::unique;
    use std::time::Duration;

    #[test]
    fn v1_clock_parts_is_second_of_minute_and_subsec_nanos() {
        let p = super::v1_clock_parts;
        assert_eq!(p(Duration::new(0, 0)), (0, 0));
        assert_eq!(p(Duration::new(59, 999_999_999)), (59, 999_999_999));
        assert_eq!(p(Duration::new(60, 5)), (0, 5));
        assert_eq!(p(Duration::new(1_700_000_081, 123)), (41, 123));
    }

    #[test]
    fn uuid_v1() {
        exec_mes("unique::uuid_v1", unique::uuid_v1);
    }

    #[test]
    fn uuid_v4() {
        exec_mes("unique::uuid_v4", unique::uuid_v4);
    }
}
