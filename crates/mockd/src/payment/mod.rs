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
        cvv: misc::replace_with_numbers("#".repeat(issuer.spec().security_code_len)),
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
    /// MasterCard: 16 digits starting with 51 to 55 or 2221 to 2720.
    MasterCard,
    /// American Express: 15 digits starting with 34 or 37. Its security code
    /// has 4 digits.
    AmericanExpress,
    /// Discover: 16 digits starting with 6011, 644 to 649 or 65.
    Discover,
    /// UnionPay (China): 16 or 19 digits starting with 62. Not every real
    /// UnionPay card passes a Luhn check, but the generated numbers do.
    UnionPay,
    /// JCB (Japan): 16 or 19 digits starting with 3528 to 3589.
    Jcb,
    /// Diners Club International: 14 digits starting with 300 to 305, 36, 38
    /// or 39.
    DinersClub,
    /// Maestro (Europe): 16 digits starting with 5018, 5020, 5038, 6304,
    /// 6759 or 6761 to 6763.
    Maestro,
    /// RuPay (India): 16 digits starting with 508 or 82.
    RuPay,
    /// Mir (Russia): 16 digits starting with 2200 to 2204.
    Mir,
}

impl CardIssuer {
    const ALL: [CardIssuer; 10] = [
        CardIssuer::Visa,
        CardIssuer::MasterCard,
        CardIssuer::AmericanExpress,
        CardIssuer::Discover,
        CardIssuer::UnionPay,
        CardIssuer::Jcb,
        CardIssuer::DinersClub,
        CardIssuer::Maestro,
        CardIssuer::RuPay,
        CardIssuer::Mir,
    ];

    fn spec(self) -> &'static data::IssuerSpec {
        match self {
            CardIssuer::Visa => &data::VISA,
            CardIssuer::MasterCard => &data::MASTERCARD,
            CardIssuer::AmericanExpress => &data::AMERICAN_EXPRESS,
            CardIssuer::Discover => &data::DISCOVER,
            CardIssuer::UnionPay => &data::UNIONPAY,
            CardIssuer::Jcb => &data::JCB,
            CardIssuer::DinersClub => &data::DINERS_CLUB,
            CardIssuer::Maestro => &data::MAESTRO,
            CardIssuer::RuPay => &data::RUPAY,
            CardIssuer::Mir => &data::MIR,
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
            CardIssuer::UnionPay => "UnionPay",
            CardIssuer::Jcb => "JCB",
            CardIssuer::DinersClub => "Diners Club",
            CardIssuer::Maestro => "Maestro",
            CardIssuer::RuPay => "RuPay",
            CardIssuer::Mir => "Mir",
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
/// The number has one of the issuer's prefixes and lengths, and the final
/// digit is the Luhn check digit. It is still a made-up number and does not
/// belong to a real account. Prefixes that other supported issuers also use
/// are left out, so each number identifies one issuer.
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
    let spec = issuer.spec();
    let range = &spec.ranges[misc::random_data_index(spec.ranges)];
    let prefix = misc::random(i64::from(range.lo), i64::from(range.hi) + 1);
    let len = spec.lengths[misc::random_data_index(spec.lengths)];
    let width = range.digits as usize;
    let filler = "#".repeat(len - width - 1);
    let payload = format!("{prefix:0width$}{}", misc::replace_with_numbers(filler));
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

/// Generate a random three-digit credit card cvv.
///
/// It does not depend on any card issuer. American Express codes have four
/// digits, so use [`credit_card`] for a code whose length matches its card.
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

    const NAMES: [&str; 10] = [
        "Visa",
        "MasterCard",
        "American Express",
        "Discover",
        "UnionPay",
        "JCB",
        "Diners Club",
        "Maestro",
        "RuPay",
        "Mir",
    ];

    /// Independent oracle: whether `number` has the length and a prefix that
    /// the named issuer allows. The rules are written out here, not read from
    /// the generator's data.
    fn matches_issuer(name: &str, number: &str) -> bool {
        let prefix = |n: usize| -> u32 { number[..n].parse().unwrap() };
        let len = number.len();
        match name {
            "Visa" => len == 16 && prefix(1) == 4,
            "MasterCard" => {
                len == 16 && ((51..=55).contains(&prefix(2)) || (2221..=2720).contains(&prefix(4)))
            }
            "American Express" => len == 15 && [34, 37].contains(&prefix(2)),
            "Discover" => {
                len == 16
                    && (prefix(4) == 6011 || (644..=649).contains(&prefix(3)) || prefix(2) == 65)
            }
            "UnionPay" => (len == 16 || len == 19) && prefix(2) == 62,
            "JCB" => (len == 16 || len == 19) && (3528..=3589).contains(&prefix(4)),
            "Diners Club" => {
                len == 14 && ((300..=305).contains(&prefix(3)) || [36, 38, 39].contains(&prefix(2)))
            }
            "Maestro" => {
                len == 16
                    && ([5018, 5020, 5038, 6304, 6759].contains(&prefix(4))
                        || (6761..=6763).contains(&prefix(4)))
            }
            "RuPay" => len == 16 && (prefix(3) == 508 || prefix(2) == 82),
            "Mir" => len == 16 && (2200..=2204).contains(&prefix(4)),
            other => panic!("unknown issuer {other}"),
        }
    }

    #[test]
    fn issuer_names() {
        let names: Vec<String> = payment::CardIssuer::ALL
            .iter()
            .map(|i| i.to_string())
            .collect();
        assert_eq!(names, NAMES);
    }

    #[test]
    fn every_issuer_spec_is_well_formed() {
        for issuer in payment::CardIssuer::ALL {
            let spec = issuer.spec();
            assert!(!spec.ranges.is_empty(), "{issuer}");
            assert!(!spec.lengths.is_empty(), "{issuer}");
            for len in spec.lengths {
                assert!((12..=19).contains(len), "{issuer} length {len}");
            }
            let shortest = *spec.lengths.iter().min().unwrap();
            for r in spec.ranges {
                assert!(r.lo <= r.hi, "{issuer} {}..{}", r.lo, r.hi);
                assert!(r.hi < 10u32.pow(r.digits), "{issuer} {}", r.hi);
                assert!(r.lo >= 10u32.pow(r.digits - 1), "{issuer} {}", r.lo);
                assert!(r.digits as usize + 1 < shortest, "{issuer}");
            }
            assert!((3..=4).contains(&spec.security_code_len), "{issuer}");
        }
    }

    #[test]
    fn credit_card_number_for_matches_only_its_own_issuer_and_passes_luhn() {
        for issuer in payment::CardIssuer::ALL {
            for _ in 0..300 {
                let n = payment::credit_card_number_for(issuer);
                assert!(matches_issuer(&issuer.to_string(), &n), "{issuer} {n}");
                for other in NAMES.iter().filter(|o| **o != issuer.to_string()) {
                    assert!(
                        !matches_issuer(other, &n),
                        "{issuer} number {n} matches {other}"
                    );
                }
                assert!(passes_luhn(&n), "{issuer} {n}");
            }
        }
    }

    #[test]
    fn credit_card_number_matches_some_issuer_and_passes_luhn() {
        for _ in 0..500 {
            let n = payment::credit_card_number();
            assert!(NAMES.iter().any(|name| matches_issuer(name, &n)), "{n}");
            assert!(passes_luhn(&n), "{n}");
        }
    }

    #[test]
    fn credit_card_type_is_a_known_issuer() {
        for _ in 0..200 {
            let t = payment::credit_card_type();
            assert!(NAMES.contains(&t.as_str()), "{t}");
        }
    }

    #[test]
    fn credit_card_number_matches_its_type() {
        for _ in 0..1000 {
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
    fn credit_card_security_code_length_follows_the_issuer() {
        for _ in 0..1000 {
            let card = payment::credit_card();
            let want = if card.type_of == "American Express" {
                4
            } else {
                3
            };
            assert_eq!(card.cvv.len(), want, "{}", card.type_of);
            assert!(card.cvv.chars().all(|c| c.is_ascii_digit()), "{}", card.cvv);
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
