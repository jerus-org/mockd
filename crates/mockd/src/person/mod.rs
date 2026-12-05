//!
//! Provides 3 functions to return mock person data.
//!
//! # Examples
//!
//! ```rust
//! use mockd::person;
//!
//!     let data = person::info(); // person::Info
//!     let data = person::ssn(); // ssn: 792671651
//!     let data = person::gender(); // gender: male
//! ```
//!
//! # Feature
//!
//! Requires the "person" feature.
//!

use crate::address;
use crate::contact;
use crate::image;
use crate::job;
use crate::misc;
use crate::name;
use crate::payment;
use std::ops::Add;

pub(crate) mod data;

/// A struct providing information about a person.
///
/// # Example
///
/// ```rust
/// let info = mockd::person::info();
///
/// println!("Credit card type: {:#?}", info);
/// ```
///
/// # Feature
///
/// Requires the "person" feature.
///
#[derive(Debug)]
pub struct Info {
    first_name: String,
    last_name: String,
    gender: String,
    ssn: String,
    image: String,
    job: job::Info,
    address: address::Info,
    contact: contact::Info,
    credit_card: payment::CreditCard,
}

/// Generate a random person info struct.
///
/// # Example
///
/// ```rust
/// let info = mockd::person::info();
///
/// println!("Credit card type: {:#?}", info);
/// ```
///
/// # Feature
///
/// Requires the "person" feature.
///
pub fn info() -> Info {
    Info {
        first_name: name::first(),
        last_name: name::last(),
        gender: gender(),
        ssn: ssn(),
        image: image::url(300, 300).add("/people"),
        job: job::info(),
        address: address::info(),
        contact: contact::info(),
        credit_card: payment::credit_card(),
    }
}

/// Generate a random number for SSN.
///
/// # Example
///
/// ```rust
/// let ssn = mockd::person::ssn();
///
/// println!("SSN: {}", ssn);
/// ```
///
/// # Feature
///
/// Requires the "person" feature.
///
pub fn ssn() -> String {
    format!(
        "{}",
        misc::random_inclusive::<i32>(100_000_000, 999_999_999)
    )
}

/// Generate a random gender.
///
/// # Example
///
/// ```rust
/// let gender = mockd::person::gender();
///
/// println!("SSN: {}", gender);
/// ```
///
/// # Feature
///
/// Requires the "person" feature.
///
pub fn gender() -> String {
    match misc::random_inclusive::<i64>(1, 2) {
        1 => "male".to_string(),
        _ => "female".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use crate::person;
    use crate::testify::exec_mes;

    #[test]
    fn ssn() {
        exec_mes("person::ssn", person::ssn);
    }

    #[test]
    fn gender() {
        exec_mes("person::gender", person::gender);
    }

    #[test]
    fn gender_is_male_or_female_and_both_occur() {
        let seen: std::collections::BTreeSet<String> = (0..500).map(|_| person::gender()).collect();
        let want: std::collections::BTreeSet<String> =
            ["female", "male"].iter().map(|s| s.to_string()).collect();
        assert_eq!(seen, want);
    }

    #[test]
    fn ssn_is_nine_digits() {
        for _ in 0..500 {
            let s = person::ssn();
            assert_eq!(s.len(), 9, "{s}");
            assert!(s.chars().all(|c| c.is_ascii_digit()), "{s}");
        }
    }
}
