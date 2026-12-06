use std::clone::Clone;

pub(crate) const HASHTAG: &str = "#";
pub(crate) const QUESTIONMARK: &str = "?";

/// Return a random value from within an array of data.
///
pub(crate) fn random_data<T: Clone>(d: &[T]) -> T {
    d[random_data_index(d)].clone()
}

/// Return a valid random index to the data within an array
///
pub(crate) fn random_data_index<T>(d: &[T]) -> usize {
    fastrand::usize(0..d.len())
}

/// Types that [`random`] can draw.
pub(crate) trait Randomable: Copy {
    /// A value from `min` up to `max`. Integer ranges exclude `max` and panic
    /// when empty; float ranges accept any bounds and are never empty.
    fn between(min: Self, max: Self) -> Self;
}

macro_rules! impl_randomable_int {
    ($($t:ident),*) => {$(
        impl Randomable for $t {
            fn between(min: Self, max: Self) -> Self {
                fastrand::$t(min..max)
            }
        }
    )*};
}

impl_randomable_int!(i8, i16, i32, i64, u128, usize);

macro_rules! impl_randomable_float {
    ($($t:ident),*) => {$(
        impl Randomable for $t {
            fn between(min: Self, max: Self) -> Self {
                min + fastrand::$t() * (max - min)
            }
        }
    )*};
}

impl_randomable_float!(f32, f64);

/// Return a random value from `min` up to, but not including, `max`
///
pub(crate) fn random<T: Randomable>(min: T, max: T) -> T {
    T::between(min, max)
}

/// Integer types that [`random_inclusive`] can step past.
pub(crate) trait Step: Copy {
    /// The next value; panics if there is none.
    fn succ(self) -> Self;
}

macro_rules! impl_step {
    ($($t:ty),*) => {$(
        impl Step for $t {
            fn succ(self) -> Self {
                self.checked_add(1)
                    .expect("an inclusive upper bound overflows the type")
            }
        }
    )*};
}

impl_step!(i8, i16, i32, i64);

/// Return a random value from `min` up to and including `max`
///
pub(crate) fn random_inclusive<T: Randomable + Step>(min: T, max: T) -> T {
    random(min, max.succ())
}

/// Replace hashtags (octothorps) in a string with random numbers
///
pub(crate) fn replace_with_numbers(s: String) -> String {
    if s.is_empty() {
        return s;
    }

    let res: Vec<String> = s
        .split("")
        .map(|s| {
            if s == HASHTAG {
                let i = random::<i64>(0, 10);
                return i.to_string();
            }
            s.to_string()
        })
        .collect();

    res.join("")
}

/// Replace question marks in string with valid hex letter
///
pub(crate) fn replace_with_letter_hex(s: String) -> String {
    if s.is_empty() {
        return s;
    }

    let letters: [&'static str; 6] = ["a", "b", "c", "d", "e", "f"];

    let res: Vec<String> = s
        .split("")
        .map(|s| {
            if s == QUESTIONMARK {
                let i = random::<usize>(0, letters.len());
                return letters[i].to_string();
            }
            s.to_string()
        })
        .collect();

    res.join("")
}

/// replace question marks in string with random letter
///
pub(crate) fn replace_with_letter(s: String) -> String {
    if s.is_empty() {
        return s;
    }

    let letters: [&'static str; 26] = [
        "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r",
        "s", "t", "u", "v", "w", "x", "y", "z",
    ];

    let res: Vec<String> = s
        .split("")
        .map(|s| {
            if s == QUESTIONMARK {
                let i = random::<usize>(0, letters.len());
                return letters[i].to_string();
            }
            s.to_string()
        })
        .collect();

    res.join("")
}

/// Return a random character from within the provided string
///
pub(crate) fn random_char_from_string(s: &[u8]) -> char {
    s[random_data_index(s)] as char
}

/// Calendar year (UTC) of a timestamp.
#[cfg(feature = "clock")]
pub(crate) fn year_of(ts: jiff::Timestamp) -> i32 {
    jiff::tz::TimeZone::UTC.to_datetime(ts).year().into()
}

/// Current calendar year (UTC).
#[cfg(feature = "clock")]
pub(crate) fn current_year() -> i32 {
    year_of(jiff::Timestamp::now())
}

#[cfg(test)]
mod tests {
    use crate::misc;

    use std::collections::BTreeSet;

    fn chars(s: String) -> BTreeSet<char> {
        s.chars().collect()
    }

    fn range(from: char, to: char) -> BTreeSet<char> {
        (from..=to).collect()
    }

    #[test]
    fn random_inclusive_reaches_both_ends_for_every_integer_type() {
        fn seen<T: misc::Randomable + misc::Step + Ord + Copy>(min: T, max: T) -> BTreeSet<T> {
            (0..500).map(|_| misc::random_inclusive(min, max)).collect()
        }
        assert_eq!(seen::<i8>(3, 7), (3..=7).collect());
        assert_eq!(seen::<i16>(3, 7), (3..=7).collect());
        assert_eq!(seen::<i32>(3, 7), (3..=7).collect());
        assert_eq!(seen::<i64>(3, 7), (3..=7).collect());
        assert_eq!(seen::<i64>(5, 5), BTreeSet::from([5]));
    }

    #[test]
    fn consecutive_draws_are_independent_in_small_ranges() {
        // Every ordered pair of two consecutive draws from 0..4 turns up.
        // 20000 pairs over 16 outcomes: a miss is about 1e-540.
        let mut pairs = BTreeSet::new();
        let mut prev = misc::random::<i64>(0, 4);
        for _ in 0..20_000 {
            let next = misc::random::<i64>(0, 4);
            pairs.insert((prev, next));
            prev = next;
        }
        assert_eq!(pairs.len(), 16);
    }

    #[test]
    fn every_second_draw_covers_a_small_range() {
        // Taking alternate draws must not pin a position in a cycle.
        let alternate: BTreeSet<i64> = (0..2_000)
            .map(|_| {
                let _ = misc::random::<i64>(0, 4);
                misc::random::<i64>(0, 4)
            })
            .collect();
        assert_eq!(alternate, (0..4).collect());
    }

    #[test]
    #[should_panic(expected = "overflows")]
    fn random_inclusive_rejects_a_maximum_it_cannot_step_past() {
        let _ = misc::random_inclusive(0i8, i8::MAX);
    }

    #[test]
    fn replace_with_numbers_generates_every_digit() {
        assert_eq!(
            chars(misc::replace_with_numbers("#".repeat(3000))),
            range('0', '9')
        );
    }

    #[test]
    fn replace_with_letter_hex_generates_every_hex_letter() {
        assert_eq!(
            chars(misc::replace_with_letter_hex("?".repeat(3000))),
            range('a', 'f')
        );
    }

    #[test]
    fn replace_with_letter_generates_every_letter() {
        assert_eq!(
            chars(misc::replace_with_letter("?".repeat(5000))),
            range('a', 'z')
        );
    }

    #[test]
    fn random_char_from_string_can_return_every_character() {
        let got: BTreeSet<char> = (0..500)
            .map(|_| misc::random_char_from_string(b"abc"))
            .collect();
        assert_eq!(got, range('a', 'c'));
    }

    #[test]
    fn random_char_from_string_accepts_a_single_character() {
        assert_eq!(misc::random_char_from_string(b"x"), 'x');
    }

    #[test]
    fn replace_helpers_leave_other_characters_alone() {
        assert_eq!(misc::replace_with_numbers("ab-".to_string()), "ab-");
        assert_eq!(misc::replace_with_letter_hex("12-".to_string()), "12-");
        assert_eq!(misc::replace_with_letter("12-".to_string()), "12-");
    }

    #[cfg(feature = "clock")]
    fn ts(secs: i64) -> jiff::Timestamp {
        jiff::Timestamp::from_second(secs).unwrap()
    }

    #[cfg(feature = "clock")]
    #[test]
    fn year_of_epoch_boundaries() {
        assert_eq!(misc::year_of(ts(0)), 1970);
        assert_eq!(misc::year_of(ts(-1)), 1969);
        assert_eq!(misc::year_of(ts(946_684_799)), 1999); // 1999-12-31T23:59:59Z
        assert_eq!(misc::year_of(ts(946_684_800)), 2000); // 2000-01-01T00:00:00Z
        assert_eq!(misc::year_of(ts(951_782_400)), 2000); // 2000-02-29 (leap day)
        assert_eq!(misc::year_of(ts(1_000_000_000)), 2001);
        assert_eq!(misc::year_of(ts(4_102_444_799)), 2099); // 2099-12-31T23:59:59Z
    }

    #[cfg(feature = "clock")]
    #[test]
    fn current_year_matches_system_clock() {
        // Independent oracle: civil-from-days over std's clock.
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let z = secs.div_euclid(86_400) + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let expected = (yoe + era * 400 + i64::from(m <= 2)) as i32;
        // The clock is read after the oracle, so a New Year rollover can add one.
        let got = misc::current_year();
        assert!(
            got == expected || got == expected + 1,
            "{got} vs {expected}"
        );
    }

    #[allow(dead_code)]
    pub static STREET_NAME: &[&str] = &[
        "Alley",
        "Avenue",
        "Branch",
        "Bridge",
        "Brook",
        "Brooks",
        "Burg",
        "Burgs",
        "Bypass",
        "Camp",
        "Canyon",
        "Cape",
        "Causeway",
        "Center",
        "Centers",
        "Circle",
        "Circles",
        "Cliff",
        "Cliffs",
        "Club",
        "Common",
        "Corner",
        "Corners",
        "Course",
        "Court",
        "Courts",
        "Cove",
        "Coves",
        "Creek",
        "Crescent",
        "Crest",
        "Crossing",
        "Crossroad",
        "Curve",
        "Dale",
        "Dam",
        "Divide",
        "Drive",
        "Drives",
        "Estate",
        "Estates",
        "Expressway",
        "Extension",
        "Extensions",
        "Fall",
        "Falls",
        "Ferry",
        "Field",
        "Fields",
        "Flat",
        "Flats",
        "Ford",
        "Fords",
        "Forest",
        "Forge",
        "Forges",
        "Fork",
        "Forks",
        "Fort",
        "Freeway",
        "Garden",
        "Gardens",
        "Gateway",
        "Glen",
        "Glens",
        "Green",
        "Greens",
        "Grove",
        "Groves",
        "Harbor",
        "Harbors",
        "Haven",
        "Heights",
        "Highway",
        "Hill",
        "Hills",
        "Hollow",
        "Inlet",
        "Island",
        "Islands",
        "Isle",
        "Junction",
        "Junctions",
        "Key",
        "Keys",
        "Knoll",
        "Knolls",
        "Lake",
        "Lakes",
        "Land",
        "Landing",
        "Lane",
        "Light",
        "Lights",
        "Loaf",
        "Lock",
        "Locks",
        "Lodge",
        "Loop",
        "Mall",
        "Manor",
        "Manors",
        "Meadow",
        "Meadows",
        "Mews",
        "Mill",
        "Mills",
        "Mission",
        "Motorway",
        "Mount",
        "Mountain",
        "Mountains",
        "Neck",
        "Orchard",
        "Oval",
        "Overpass",
        "Park",
        "Parks",
        "Parkway",
        "Parkways",
        "Pass",
        "Passage",
        "Path",
        "Pike",
        "Pine",
        "Pines",
        "Place",
        "Plain",
        "Plains",
        "Plaza",
        "Point",
        "Points",
        "Port",
        "Ports",
        "Prairie",
        "Radial",
        "Ramp",
        "Ranch",
        "Rapid",
        "Rapids",
        "Rest",
        "Ridge",
        "Ridges",
        "River",
        "Road",
        "Roads",
        "Route",
        "Row",
        "Rue",
        "Run",
        "Shoal",
        "Shoals",
        "Shore",
        "Shores",
        "Skyway",
        "Spring",
        "Springs",
        "Spur",
        "Spurs",
        "Square",
        "Squares",
        "Station",
        "Stravenue",
        "Stream",
        "Street",
        "Streets",
        "Summit",
        "Terrace",
        "Throughway",
        "Trace",
        "Track",
        "Trafficway",
        "Trail",
        "Tunnel",
        "Turnpike",
        "Underpass",
        "Union",
        "Unions",
        "Valley",
        "Valleys",
        "Via",
        "Viaduct",
        "View",
        "Views",
        "Village",
        "Villages",
        "Ville",
        "Vista",
        "Walk",
        "Walks",
        "Wall",
        "Way",
        "Ways",
        "Well",
        "Wells",
    ];

    #[test]
    fn random_data_test() {
        let mut street1 = misc::random_data(STREET_NAME);
        println!("{street1}");

        street1 = misc::random_data(STREET_NAME);
        println!("{street1}");

        street1 = misc::random_data(STREET_NAME);
        println!("{street1}");
    }

    #[test]
    fn random_data_str() {
        let street = misc::random_data(STREET_NAME);
        // let street_names = vec![STREET_NAME];
        assert!(STREET_NAME.contains(&street));
    }

    #[test]
    fn replace_with_numbers() {
        let data1 = "a####".to_string();
        let data2 = misc::replace_with_numbers("a####".to_string());
        assert_ne!(data1, data2);
    }
}
