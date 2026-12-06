//!
//! Provides 1 function to return mock password data.
//!
//! # Examples
//!
//! ```rust
//! use mockd::password;
//!     let upper = true;
//!     let numeric = true;
//!     let special = true;
//!     let num = 27;
//!
//!     let data = password::generate(upper, numeric, special, num); // #9e1Vv5s&Ng8L-#9@=!6+s1+0@R
//! ```
//!
//! # Feature
//!
//! Requires the "password" feature.
//!

use crate::misc;

/// Generate a random password.
///
/// # inputs
/// * upper - if true include upper case letters
/// * numeric - if true include numbers
/// * special - if true include symbols
/// * num - number of characters in password
///
/// The generator always uses lower case letters and enforces a minimum
/// password length of five characters.
///
/// # Example
///
/// ```rust
/// let password = mockd::password::generate(true, true, false, 10);
///
/// println!("Password: {}", password);
/// ```
///
/// # Feature
///
/// Requires the "password" feature.
///
pub fn generate(upper: bool, numeric: bool, special: bool, num: i8) -> String {
    let num = num.max(5);

    let mut opts = vec![1i8];
    if upper {
        opts.push(2);
    }
    if numeric {
        opts.push(3);
    }
    if special {
        opts.push(4);
    }

    let lower_str = b"abcdefghijklmnopqrstuvwxyz";
    let upper_str = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let numeric_str = b"0123456789";
    let special_str = b"!@#$%&*+-=?";

    (0..num)
        .map(|_| match opts[misc::random_data_index(opts.as_slice())] {
            2 => misc::random_char_from_string(upper_str),
            3 => misc::random_char_from_string(numeric_str),
            4 => misc::random_char_from_string(special_str),
            _ => misc::random_char_from_string(lower_str),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::password;
    use crate::testify::exec_mes;

    #[test]
    fn password_generate() {
        exec_mes("password::generate", || {
            password::generate(true, true, true, 26)
        });
    }

    #[test]
    fn length_equals_requested() {
        for flags in 0..8u8 {
            let (u, n, s) = (flags & 1 != 0, flags & 2 != 0, flags & 4 != 0);
            for num in [5i8, 6, 10, 26, 127] {
                for _ in 0..20 {
                    assert_eq!(password::generate(u, n, s, num).len(), num as usize);
                }
            }
        }
    }

    #[test]
    fn characters_stay_within_enabled_classes() {
        for flags in 0..8u8 {
            let (u, n, s) = (flags & 1 != 0, flags & 2 != 0, flags & 4 != 0);
            let mut allowed = String::from("abcdefghijklmnopqrstuvwxyz");
            if u {
                allowed.push_str("ABCDEFGHIJKLMNOPQRSTUVWXYZ");
            }
            if n {
                allowed.push_str("0123456789");
            }
            if s {
                allowed.push_str("!@#$%&*+-=?");
            }
            let mut seen = String::new();
            for _ in 0..400 {
                seen.push_str(&password::generate(u, n, s, 20));
            }
            assert!(seen.chars().all(|c| allowed.contains(c)), "flags {flags}");
        }
    }

    #[test]
    fn every_enabled_class_appears() {
        let classes = [
            "abcdefghijklmnopqrstuvwxyz",
            "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
            "0123456789",
            "!@#$%&*+-=?",
        ];
        for flags in 0..8u8 {
            let (u, n, s) = (flags & 1 != 0, flags & 2 != 0, flags & 4 != 0);
            let enabled = [true, u, n, s];
            let mut seen = String::new();
            for _ in 0..400 {
                seen.push_str(&password::generate(u, n, s, 20));
            }
            // 8000 draws over at most four classes: a miss is about 1e-1000.
            for (class, on) in classes.iter().zip(enabled) {
                assert_eq!(
                    seen.chars().any(|c| class.contains(c)),
                    on,
                    "flags {flags}, class {class}"
                );
            }
        }
    }

    #[test]
    fn below_minimum_gives_five() {
        for num in [i8::MIN, -1, 0, 1, 4, 5] {
            assert_eq!(password::generate(true, true, true, num).len(), 5);
        }
    }
}
