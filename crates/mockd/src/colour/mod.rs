//!
//! Provides 4 functions to return mock colour data.
//!
//! # Examples
//!
//! ```rust
//! use mockd::colour;
//!
//!     let data = colour::full(); // full: LightYellow
//!     let data = colour::hex(); // hex: #662461
//!     let data = colour::safe(); // safe: black
//!     let data = colour::rgb(); // rgb: [162, 98, 22]
//! ```
//!
//! # Feature
//!
//! Requires the "colour" feature.
//!

use crate::misc;
pub(crate) mod data;

/// Generate a random colour name.
///
/// # Example
///
/// ```rust
/// let colour = mockd::colour::full();
///
/// println!("Color name from full colour name list: {}", colour);
/// ```
///
/// # Feature
///
/// Requires the "colour" feature.
///
pub fn full() -> String {
    misc::random_data(data::FULL).to_string()
}

/// Generate a random colour hex code.
///
/// # Example
///
/// ```rust
/// let hex = mockd::colour::hex();
///
/// println!("Color hex: {}", hex);
/// ```
///
/// # Feature
///
/// Requires the "colour" feature.
///
pub fn hex() -> String {
    let mut rand: [&'static str; 6] = [
        misc::HASHTAG,
        misc::HASHTAG,
        misc::HASHTAG,
        misc::HASHTAG,
        misc::HASHTAG,
        misc::HASHTAG,
    ];

    for slot in rand.iter_mut() {
        match misc::random_inclusive::<i8>(0, 1) {
            0 => *slot = misc::HASHTAG,
            1 => *slot = misc::QUESTIONMARK,
            _ => println!("impossible"),
        }
    }

    format!(
        "#{}",
        misc::replace_with_letter_hex(misc::replace_with_numbers(rand.join("")))
    )
}

/// Generate a random safe colour.
///
/// # Example
///
/// ```rust
/// let safe_colour = mockd::colour::safe();
///
/// println!("Safe colour: {}", safe_colour);
/// ```
///
/// # Feature
///
/// Requires the "colour" feature.
///
pub fn safe() -> String {
    misc::random_data(data::SAFE).to_string()
}

/// Generate an array of three random rgb numbers.
///
/// # Example
///
/// ```rust
/// let rgb = mockd::colour::rgb();
///
/// println!("Red: {}", rgb[0]);
/// println!("Green: {}", rgb[1]);
/// println!("Blue: {}", rgb[2]);
/// ```
///
/// # Feature
///
/// Requires the "colour" feature.
///
pub fn rgb() -> [i16; 3] {
    [
        misc::random_inclusive::<i16>(0, 255),
        misc::random_inclusive::<i16>(0, 255),
        misc::random_inclusive::<i16>(0, 255),
    ]
}

#[cfg(test)]
mod tests {
    use crate::colour;
    use crate::testify::exec_mes;

    #[test]
    fn full() {
        exec_mes("colour::full", colour::full);
    }

    #[test]
    fn hex() {
        exec_mes("colour::hex", colour::hex);
    }

    #[test]
    fn safe() {
        exec_mes("colour::safe", colour::safe);
    }

    #[test]
    fn rgb() {
        exec_mes("colour::rgb", || format!("{:?}", colour::rgb()));
    }

    #[test]
    fn hex_colours_can_contain_letters_and_stay_well_formed() {
        let mut with_letters = 0;
        for _ in 0..500 {
            let h = colour::hex();
            assert_eq!(h.len(), 7, "{h}");
            assert!(h.starts_with('#'), "{h}");
            assert!(h[1..].chars().all(|c| c.is_ascii_hexdigit()), "{h}");
            if h[1..].chars().any(|c| c.is_ascii_alphabetic()) {
                with_letters += 1;
            }
        }
        assert!(with_letters > 100, "only {with_letters} of 500 had letters");
    }

    #[test]
    fn every_hex_digit_position_can_be_a_letter() {
        let mut seen = [false; 6];
        for _ in 0..2000 {
            let h = colour::hex();
            for (i, c) in h[1..].chars().enumerate() {
                if c.is_ascii_alphabetic() {
                    seen[i] = true;
                }
            }
        }
        assert_eq!(seen, [true; 6]);
    }

    #[test]
    fn rgb_covers_zero_to_two_hundred_fifty_five() {
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..30000 {
            seen.extend(colour::rgb());
        }
        let want: std::collections::BTreeSet<i16> = (0..=255).collect();
        assert_eq!(seen, want);
    }
}
