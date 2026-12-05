// Number templates per issuer. Each `#` becomes a random digit, except the
// last, which is replaced by the Luhn check digit.
pub static VISA: &[&str] = &["4###############", "4###############"];

pub static MASTERCARD: &[&str] = &["222100##########", "272099##########"];

pub static AMERICAN_EXPRESS: &[&str] = &["34#############", "37#############"];

pub static DISCOVER: &[&str] = &["65##############", "65##############"];
