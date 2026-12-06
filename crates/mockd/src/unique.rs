//!
//! Provides 2 functions to return mock unique data.
//!
//! # Examples
//!
//! ```rust
//! use mockd::unique;
//!
//!     let data = unique::uuid_v1(); // uuid_v1: 1f0d3a5e-9c1b-11f1-8a2b-010203040506
//!     let data = unique::uuid_v4(); // uuid_v4: a474961e-936a-4897-966a-15fcff7bbc87
//! ```
//!
//! # Feature
//!
//! Requires the "unique" feature.
//!

use crate::random;
use uuid::{Builder, Uuid};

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
    Uuid::now_v1(&[1, 2, 3, 4, 5, 6]).to_string()
}

/// Generate a v4 uuid.
///
/// Normally the uuid comes from the operating system. After
/// [`crate::random::seed`] has been called on the thread it comes from mockd's
/// seeded generator instead, so the same seed gives the same uuids; do not use
/// seeded uuids where they must be unguessable. [`crate::random::unseed`]
/// restores the operating system source.
///
/// # Example
///
/// ```rust
/// // Normal: a new uuid from the operating system each time.
/// let uuid = mockd::unique::uuid_v4();
/// println!("Uuid: {}", uuid);
///
/// // Predictable: the same seed gives the same uuids on this thread.
/// mockd::random::seed(42);
/// let first = mockd::unique::uuid_v4();
/// // Seeding again restarts the sequence. It is here only so the example can
/// // show that the same seed gives the same uuid.
/// mockd::random::seed(42);
/// assert_eq!(first, mockd::unique::uuid_v4());
///
/// // Back to normal.
/// mockd::random::unseed();
/// ```
///
/// # Feature
///
/// Requires the "unique" feature.
///
pub fn uuid_v4() -> String {
    if random::is_seeded() {
        Builder::from_random_bytes(fastrand::u128(..).to_le_bytes())
            .into_uuid()
            .to_string()
    } else {
        Uuid::new_v4().to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::testify::exec_mes;
    use crate::unique;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn uuid_v1() {
        exec_mes("unique::uuid_v1", unique::uuid_v1);
    }

    #[test]
    fn uuid_v1_time_field_is_the_current_unix_time() {
        let before = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let id = uuid::Uuid::parse_str(&unique::uuid_v1()).unwrap();
        let after = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        assert_eq!(id.get_version_num(), 1);
        let (secs, _) = id.get_timestamp().unwrap().to_unix();
        assert!(
            secs + 2 >= before && secs <= after + 2,
            "time field {secs} not within 2s of {before}..{after}"
        );
    }

    #[test]
    fn uuid_v1_consecutive_calls_differ() {
        let ids: std::collections::HashSet<String> = (0..1000).map(|_| unique::uuid_v1()).collect();
        assert_eq!(ids.len(), 1000);
    }

    #[test]
    fn uuid_v4() {
        exec_mes("unique::uuid_v4", unique::uuid_v4);
    }

    #[test]
    fn uuid_v4_is_a_version_4_uuid() {
        for _ in 0..100 {
            let id = uuid::Uuid::parse_str(&unique::uuid_v4()).unwrap();
            assert_eq!(id.get_version_num(), 4);
            assert_eq!(id.get_variant(), uuid::Variant::RFC4122);
        }
    }

    #[test]
    fn unseeded_uuid_v4_ignores_the_shared_generator() {
        // Reseeding the underlying generator directly, without `random::seed`,
        // must not make uuids repeat: unseeded uuids come from the OS.
        fastrand::seed(5);
        let first = unique::uuid_v4();
        fastrand::seed(5);
        assert_ne!(first, unique::uuid_v4());
    }

    #[test]
    fn seeded_uuid_v4_repeats_and_unseed_restores_the_os_source() {
        crate::random::seed(5);
        let first = unique::uuid_v4();
        crate::random::seed(5);
        assert_eq!(first, unique::uuid_v4());
        crate::random::unseed();
        crate::random::seed(5);
        let again = unique::uuid_v4();
        crate::random::unseed();
        assert_eq!(first, again);
        let a = unique::uuid_v4();
        crate::random::unseed();
        assert_ne!(a, unique::uuid_v4());
    }

    #[test]
    fn uuid_v4_is_unique() {
        let ids: std::collections::BTreeSet<String> =
            (0..1_000).map(|_| unique::uuid_v4()).collect();
        assert_eq!(ids.len(), 1_000);
    }
}
