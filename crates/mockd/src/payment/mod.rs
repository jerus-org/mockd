//!
//! Provides 6 functions to return mock payment data.
//!
//! # Examples
//!
//! ```rust
//! use mockd::payment;
//!
//!     let data = payment::credit_card(); // payment::CreditCard
//!     let data = payment::credit_card_type(); // credit_card_type: Discover
//!     let data = payment::credit_card_number(); // credit_card_number: 341545247171534
//!     let data = payment::credit_card_number_for(payment::CardIssuer::Visa); // a Visa number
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
    let issuer = CardIssuer::random();
    CreditCard {
        type_of: issuer.to_string(),
        number: credit_card_number_for(issuer),
        exp: credit_card_exp(),
        cvv: credit_card_cvv(),
    }
}

/// A credit card issuer.
///
/// # Example
///
/// ```rust
/// use mockd::payment::CardIssuer;
///
/// assert_eq!(CardIssuer::AmericanExpress.to_string(), "American Express");
/// ```
///
/// # Feature
///
/// Requires the "payment" feature.
///
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CardIssuer {
    /// Visa: 16 digits starting with 4.
    Visa,
    /// MasterCard: 16 digits starting with 222100 or 272099.
    MasterCard,
    /// American Express: 15 digits starting with 34 or 37.
    AmericanExpress,
    /// Discover: 16 digits starting with 65.
    Discover,
}

impl CardIssuer {
    const ALL: [CardIssuer; 4] = [
        CardIssuer::Visa,
        CardIssuer::MasterCard,
        CardIssuer::AmericanExpress,
        CardIssuer::Discover,
    ];

    fn templates(self) -> &'static [&'static str] {
        match self {
            CardIssuer::Visa => data::VISA,
            CardIssuer::MasterCard => data::MASTERCARD,
            CardIssuer::AmericanExpress => data::AMERICAN_EXPRESS,
            CardIssuer::Discover => data::DISCOVER,
        }
    }

    fn random() -> CardIssuer {
        misc::random_data(&Self::ALL)
    }
}

impl std::fmt::Display for CardIssuer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            CardIssuer::Visa => "Visa",
            CardIssuer::MasterCard => "MasterCard",
            CardIssuer::AmericanExpress => "American Express",
            CardIssuer::Discover => "Discover",
        })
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
    CardIssuer::random().to_string()
}

/// Generate a random credit card number.
///
/// The final digit is the Luhn check digit, so the number passes a Luhn
/// check. It is still a made-up number and does not belong to a real account.
///
/// The issuer is chosen at random and is independent of any other call. Use
/// [`credit_card`] for a number that matches its card type, or
/// [`credit_card_number_for`] to choose the issuer.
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
    credit_card_number_for(CardIssuer::random())
}

/// Generate a random credit card number for the given issuer.
///
/// The number has the issuer's prefix and length, and the final digit is the
/// Luhn check digit. It is still a made-up number and does not belong to a
/// real account.
///
/// # Example
///
/// ```rust
/// use mockd::payment::{credit_card_number_for, CardIssuer};
///
/// let card_number = credit_card_number_for(CardIssuer::AmericanExpress);
///
/// assert_eq!(card_number.len(), 15);
/// ```
///
/// # Feature
///
/// Requires the "payment" feature.
///
pub fn credit_card_number_for(issuer: CardIssuer) -> String {
    number_from_template(misc::random_data(issuer.templates()))
}

/// Fill a template and set its last digit to the Luhn check digit.
fn number_from_template(template: &str) -> String {
    // Every template ends in a `#` that is replaced by the check digit.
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
    fn every_template_is_digits_and_hashes_ending_in_the_check_digit_placeholder() {
        for issuer in payment::CardIssuer::ALL {
            for t in issuer.templates() {
                assert!(t.ends_with('#'), "{issuer}: {t}");
                assert!(
                    t.chars().all(|c| c == '#' || c.is_ascii_digit()),
                    "{issuer}: {t}"
                );
            }
        }
    }

    #[test]
    fn credit_card_number_for_matches_the_issuer_and_passes_luhn() {
        for issuer in payment::CardIssuer::ALL {
            for _ in 0..200 {
                let n = payment::credit_card_number_for(issuer);
                assert!(matches_issuer(&issuer.to_string(), &n), "{issuer} {n}");
                assert!(passes_luhn(&n), "{issuer} {n}");
            }
        }
    }

    #[test]
    fn issuer_names() {
        assert_eq!(payment::CardIssuer::Visa.to_string(), "Visa");
        assert_eq!(payment::CardIssuer::MasterCard.to_string(), "MasterCard");
        assert_eq!(
            payment::CardIssuer::AmericanExpress.to_string(),
            "American Express"
        );
        assert_eq!(payment::CardIssuer::Discover.to_string(), "Discover");
    }

    #[test]
    fn credit_card_type_is_a_known_issuer() {
        for _ in 0..200 {
            let t = payment::credit_card_type();
            assert!(
                payment::CardIssuer::ALL.iter().any(|i| i.to_string() == t),
                "{t}"
            );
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

    /// Whether `number` has the length and prefix of the named issuer.
    fn matches_issuer(name: &str, number: &str) -> bool {
        let (len, prefixes): (usize, &[&str]) = match name {
            "Visa" => (16, &["4"]),
            "MasterCard" => (16, &["222100", "272099"]),
            "American Express" => (15, &["34", "37"]),
            "Discover" => (16, &["65"]),
            other => panic!("unknown issuer {other}"),
        };
        number.len() == len && prefixes.iter().any(|p| number.starts_with(p))
    }

    #[test]
    fn credit_card_number_matches_its_type() {
        for _ in 0..500 {
            let card = payment::credit_card();
            assert!(
                matches_issuer(&card.type_of, &card.number),
                "{} {}",
                card.type_of,
                card.number
            );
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
