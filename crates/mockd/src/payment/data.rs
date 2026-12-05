/// A run of card number prefixes: every value from `lo` to `hi`, each written
/// with exactly `digits` digits.
pub struct PrefixRange {
    pub lo: u32,
    pub hi: u32,
    pub digits: u32,
}

/// What a card issuer's numbers look like.
pub struct IssuerSpec {
    /// Allowed prefixes. Ranges must not overlap another issuer's.
    pub ranges: &'static [PrefixRange],
    /// Allowed total lengths, including the Luhn check digit.
    pub lengths: &'static [usize],
    /// Length of the card security code (CVV or CID).
    pub security_code_len: usize,
}

const fn range(lo: u32, hi: u32, digits: u32) -> PrefixRange {
    PrefixRange { lo, hi, digits }
}

pub static VISA: IssuerSpec = IssuerSpec {
    ranges: &[range(4, 4, 1)],
    lengths: &[16],
    security_code_len: 3,
};

pub static MASTERCARD: IssuerSpec = IssuerSpec {
    ranges: &[range(51, 55, 2), range(2221, 2720, 4)],
    lengths: &[16],
    security_code_len: 3,
};

pub static AMERICAN_EXPRESS: IssuerSpec = IssuerSpec {
    ranges: &[range(34, 34, 2), range(37, 37, 2)],
    lengths: &[15],
    security_code_len: 4,
};

pub static DISCOVER: IssuerSpec = IssuerSpec {
    ranges: &[range(6011, 6011, 4), range(644, 649, 3), range(65, 65, 2)],
    lengths: &[16],
    security_code_len: 3,
};

// Not every UnionPay card passes a Luhn check; the generated numbers do.
pub static UNIONPAY: IssuerSpec = IssuerSpec {
    ranges: &[range(62, 62, 2)],
    lengths: &[16, 19],
    security_code_len: 3,
};

pub static JCB: IssuerSpec = IssuerSpec {
    ranges: &[range(3528, 3589, 4)],
    lengths: &[16, 19],
    security_code_len: 3,
};

pub static DINERS_CLUB: IssuerSpec = IssuerSpec {
    ranges: &[range(300, 305, 3), range(36, 36, 2), range(38, 39, 2)],
    lengths: &[14],
    security_code_len: 3,
};

// Maestro's wider 50 and 56 to 69 range overlaps other issuers, so only
// prefixes that no other supported issuer uses are listed.
pub static MAESTRO: IssuerSpec = IssuerSpec {
    ranges: &[
        range(5018, 5018, 4),
        range(5020, 5020, 4),
        range(5038, 5038, 4),
        range(6304, 6304, 4),
        range(6759, 6759, 4),
        range(6761, 6763, 4),
    ],
    lengths: &[16],
    security_code_len: 3,
};

// RuPay shares 60, 65 and 81 with Discover or UnionPay, so they are left out.
pub static RUPAY: IssuerSpec = IssuerSpec {
    ranges: &[range(508, 508, 3), range(82, 82, 2)],
    lengths: &[16],
    security_code_len: 3,
};

pub static MIR: IssuerSpec = IssuerSpec {
    ranges: &[range(2200, 2204, 4)],
    lengths: &[16],
    security_code_len: 3,
};
