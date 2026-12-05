//!
//! Provides 5 functions to return mock payment data.
//!
//! # Examples
//!
//! ```rust
//! use mockd::payment;
//!
//!     let data = payment::credit_card(); // payment::CreditCard
//!     let data = payment::credit_card_type(); // credit_card_type: Discover
//!     let data = payment::credit_card_number(); // credit_card_number: 341545247171534
//!     let data = payment::credit_card_exp(); // credit_card_exp: 04/21
//!     let data = payment::credit_card_cvv(); // credit_card_cvv: 537
//! ```
//!
//! # Feature
//!
//! Requires the "payment" feature.
//!

use crate::misc;

mod data;

/// Struct to describe a credit card.
///
/// #Example
///
/// ```rust
/// let credit_card= mockd::payment::credit_card();
///
/// println!("Credit Card: {:#?}", credit_card);
/// ```
///
/// # Feature
///
/// Requires the "payment" feature.
///
#[derive(Debug)]
pub struct CreditCard {
    type_of: String,
    number: String,
    exp: String,
    cvv: String,
}

/// Generate a random credit card data set.
///
/// # Example
///
/// ```rust
/// let credit_card= mockd::payment::credit_card();
///
/// println!("Credit Card: {:#?}", credit_card);
/// ```
///
/// # Feature
///
/// Requires the "payment" feature.
///
pub fn credit_card() -> CreditCard {
    CreditCard {
        type_of: credit_card_type(),
        number: credit_card_number(),
        exp: credit_card_exp(),
        cvv: credit_card_cvv(),
    }
}

/// Pick a random credit card type from the type dictionary.
///
/// # Example
///
/// ```rust
/// let card_type = mockd::payment::credit_card_type();
///
/// println!("Credit card type: {}", card_type);
/// ```
///
/// # Feature
///
/// Requires the "payment" feature.
///
pub fn credit_card_type() -> String {
    misc::random_data(data::CARD_TYPE).to_string()
}

/// Generate a random credit card number.
///
/// The final digit is the Luhn check digit, so the number passes a Luhn
/// check. It is still a made-up number and does not belong to a real account.
///
/// # Example
///
/// ```rust
/// let card_number = mockd::payment::credit_card_number();
///
/// println!("Credit card number: {}", card_number);
/// ```
///
/// # Feature
///
/// Requires the "payment" feature.
///
pub fn credit_card_number() -> String {
    // Every template ends in a `#` that is replaced by the check digit.
    let template = misc::random_data(data::NUMBER);
    let payload = misc::replace_with_numbers(template[..template.len() - 1].to_string());
    let check = luhn_check_digit(&payload);
    format!("{payload}{check}")
}

/// The digit that makes `payload` followed by that digit pass a Luhn check.
///
/// `payload` must hold only ASCII digits.
fn luhn_check_digit(payload: &str) -> u32 {
    let sum: u32 = payload
        .chars()
        .rev()
        .enumerate()
        .map(|(i, c)| {
            let d = c.to_digit(10).expect("payload must be digits");
            // The check digit takes position 0, so the payload's last digit is doubled.
            if i % 2 == 0 {
                let doubled = d * 2;
                if doubled > 9 {
                    doubled - 9
                } else {
                    doubled
                }
            } else {
                d
            }
        })
        .sum();
    (10 - sum % 10) % 10
}

// Generate a random credit card expiry date.
///
/// # Example
///
/// ```rust
/// let card_exp = mockd::payment::credit_card_exp();
///
/// println!("Credit card expiry date: {}", card_exp);
/// ```
///
/// # Feature
///
/// Requires the "payment" feature.
///
pub fn credit_card_exp() -> String {
    let current_year = misc::current_year() - 2000;
    let month = misc::random(1_i8, 12_i8);
    if month < 10 {
        format!(
            "{}/{}",
            format!("0{month}").as_str(),
            current_year + misc::random(1_i32, 10_i32)
        )
    } else {
        format!(
            "{}/{}",
            format!("{month}").as_str(),
            current_year + misc::random(1_i32, 10_i32)
        )
    }
}

/// Generate a random credit card cvv.
///
/// # Example
///
/// ```rust
/// let card_ccv = mockd::payment::credit_card_cvv();
///
/// println!("Credit card ccv: {}", card_ccv);
/// ```
///
/// # Feature
///
/// Requires the "payment" feature.
///
pub fn credit_card_cvv() -> String {
    misc::replace_with_numbers("###".to_string())
}

#[cfg(test)]
mod tests {
    use crate::payment;
    use crate::testify::exec_mes;

    #[test]
    fn credit_card_exp_year_is_one_to_ten_years_ahead() {
        for _ in 0..200 {
            let before = crate::misc::current_year() % 100;
            let exp = payment::credit_card_exp();
            let after = crate::misc::current_year() % 100;
            let yy: i32 = exp.split('/').nth(1).unwrap().parse().unwrap();
            // Allow for a century or New Year rollover between the reads.
            let ok = (before + 1..=after + 10).contains(&yy);
            assert!(ok, "{exp} (current {before}..{after})");
        }
    }

    /// Independent oracle: walk the digits from the right, doubling every
    /// second one, and require the digit sum to be a multiple of ten.
    fn passes_luhn(number: &str) -> bool {
        let mut sum = 0;
        for (i, c) in number.chars().rev().enumerate() {
            let mut d = c.to_digit(10).expect("digits only");
            if i % 2 == 1 {
                d *= 2;
                if d > 9 {
                    d -= 9;
                }
            }
            sum += d;
        }
        sum % 10 == 0
    }

    #[test]
    fn passes_luhn_accepts_and_rejects_known_numbers() {
        assert!(passes_luhn("4111111111111111"));
        assert!(passes_luhn("378282246310005"));
        assert!(!passes_luhn("4111111111111112"));
    }

    #[test]
    fn luhn_check_digit_matches_known_numbers() {
        assert_eq!(super::luhn_check_digit("7992739871"), 3);
        assert_eq!(super::luhn_check_digit("411111111111111"), 1);
        assert_eq!(super::luhn_check_digit("37828224631000"), 5);
        assert_eq!(super::luhn_check_digit("0"), 0);
    }

    #[test]
    fn every_number_template_ends_in_the_check_digit_placeholder() {
        for t in super::data::NUMBER {
            assert!(t.ends_with('#'), "{t}");
        }
    }

    #[test]
    fn credit_card_number_passes_the_luhn_check() {
        for _ in 0..500 {
            let n = payment::credit_card_number();
            assert!(passes_luhn(&n), "{n}");
        }
    }

    #[test]
    fn credit_card_number_keeps_the_issuer_length_and_prefix() {
        for _ in 0..500 {
            let n = payment::credit_card_number();
            let ok = match n.len() {
                15 => n.starts_with("34") || n.starts_with("37"),
                16 => ["4", "222100", "272099", "65"]
                    .iter()
                    .any(|p| n.starts_with(p)),
                _ => false,
            };
            assert!(ok, "{n}");
        }
    }

    #[test]
    fn credit_card_type() {
        exec_mes("payment::credit_card_type", payment::credit_card_type);
    }

    #[test]
    fn credit_card_number() {
        exec_mes("payment::credit_card_number", || {
            payment::credit_card_number()
        });
    }

    #[test]
    fn credit_card_exp() {
        exec_mes("payment::credit_card_exp", payment::credit_card_exp);
    }

    #[test]
    fn credit_card_cvv() {
        exec_mes("payment::credit_card_cvv", payment::credit_card_cvv);
    }
}
