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

use uuid::Uuid;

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
}
