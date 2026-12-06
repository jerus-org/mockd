//!
//! Seed the generators and pick random items from your own data.
//!
//! Generators are unseeded by default: every thread starts from a random seed
//! and every run gives different data. Call [`seed`] on a thread to make its
//! data repeatable, and [`unseed`] to go back. `unique::uuid_v4` follows the
//! same switch, drawing from the operating system when unseeded and from the
//! seeded generator after [`seed`].
//!
//! # Examples
//!
//! ```rust
//! use mockd::random;
//!
//! let ids = [101, 102, 103];
//! let id = random::random_data(&ids); // Some(&102)
//!
//! random::seed(42);
//! let first = random::random_data(&ids);
//! random::seed(42);
//! assert_eq!(first, random::random_data(&ids));
//! ```
//!
//! # Feature
//!
//! Requires the "misc" feature, which every generator feature already enables.
//!

use crate::misc;

use std::cell::Cell;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;

thread_local! {
    static SEEDED: Cell<bool> = const { Cell::new(false) };
}

/// Seed the random number generator of the calling thread.
///
/// After seeding, the same sequence of calls on this thread gives the same
/// data, so fixtures can be reproduced. The seed affects only the calling
/// thread, and threads it spawns start unseeded: seed each thread, or each
/// test, that needs repeatable data. Use a
/// different seed for tests that write to the same database, or their ids
/// will collide. Call [`unseed`] to return the thread to its normal
/// behaviour.
///
/// Without a call to `seed` every thread starts from a random seed.
///
/// The same seed gives the same data only for the same version of mockd,
/// because the word lists and generators change between versions. A few
/// generators depend on something other than the generator: those in
/// `datetime` that read the clock, `vehicle::info`, whose model year runs up
/// to the current year, and `unique::uuid_v1`, which is built from the time.
///
/// `unique::uuid_v4` is the one generator with two sources. Unseeded it draws
/// from the operating system and is suitable for ids that must not collide.
/// After `seed` it draws from the seeded generator, so it repeats, and it
/// must not be used where ids must be unguessable.
///
/// # Example
///
/// ```rust
/// mockd::random::seed(42);
/// let first = mockd::random::random_data(&[1, 2, 3, 4, 5]).copied();
///
/// mockd::random::seed(42);
/// let again = mockd::random::random_data(&[1, 2, 3, 4, 5]).copied();
///
/// assert_eq!(first, again);
/// ```
///
/// # Feature
///
/// Requires the "misc" feature.
///
pub fn seed(seed: u64) {
    fastrand::seed(seed);
    SEEDED.with(|s| s.set(true));
}

/// Return the calling thread to its normal, unseeded behaviour.
///
/// The generator is reseeded from operating system randomness, and
/// `unique::uuid_v4` goes back to drawing from the operating system. Calling
/// it on a thread that was never seeded is harmless.
///
/// # Example
///
/// ```rust
/// mockd::random::seed(42);
/// // ... repeatable data ...
/// mockd::random::unseed();
/// // ... normal, unrepeatable data again ...
/// ```
///
/// # Feature
///
/// Requires the "misc" feature.
///
pub fn unseed() {
    // `RandomState` takes its keys from the operating system.
    fastrand::seed(RandomState::new().hash_one(0u8));
    SEEDED.with(|s| s.set(false));
}

/// Whether [`seed`] has been called on this thread since the thread started
/// or since [`unseed`].
pub(crate) fn is_seeded() -> bool {
    SEEDED.with(Cell::get)
}

/// Pick a random item from a slice, or `None` if the slice is empty.
///
/// Uses the same generator as the rest of mockd, so [`seed`] makes the
/// picks repeatable.
///
/// # Example
///
/// ```rust
/// let ids = [101, 102, 103];
///
/// let id = mockd::random::random_data(&ids);
///
/// assert!(id.is_some());
/// assert_eq!(mockd::random::random_data::<u8>(&[]), None);
/// ```
///
/// # Feature
///
/// Requires the "misc" feature.
///
pub fn random_data<T>(items: &[T]) -> Option<&T> {
    if items.is_empty() {
        return None;
    }
    items.get(misc::random_data_index(items))
}

#[cfg(test)]
mod tests {
    use crate::random;

    use std::collections::BTreeSet;

    fn draws(seed: u64) -> Vec<u32> {
        let items: Vec<u32> = (0..1_000).collect();
        random::seed(seed);
        (0..50)
            .map(|_| *random::random_data(&items).unwrap())
            .collect()
    }

    #[test]
    fn the_same_seed_repeats_the_same_picks() {
        assert_eq!(draws(42), draws(42));
    }

    #[test]
    fn different_seeds_give_different_picks() {
        assert_ne!(draws(1), draws(2));
    }

    #[test]
    fn seed_marks_the_thread_seeded_and_unseed_clears_it() {
        assert!(!random::is_seeded());
        random::seed(1);
        assert!(random::is_seeded());
        random::unseed();
        assert!(!random::is_seeded());
    }

    #[test]
    fn unseed_gives_fresh_picks_instead_of_repeating_the_seed() {
        let items: Vec<u32> = (0..1_000).collect();
        let pick = || -> Vec<u32> {
            (0..50)
                .map(|_| *random::random_data(&items).unwrap())
                .collect()
        };
        random::seed(9);
        let seeded = pick();
        random::unseed();
        let first = pick();
        random::unseed();
        let second = pick();
        random::seed(9);
        assert_eq!(seeded, pick());
        assert_ne!(first, second);
        assert_ne!(seeded, first);
    }

    #[test]
    fn random_data_returns_none_for_an_empty_slice() {
        let empty: [u8; 0] = [];
        assert_eq!(random::random_data(&empty), None);
    }

    #[test]
    fn random_data_returns_the_only_item() {
        assert_eq!(random::random_data(&["only"]), Some(&"only"));
    }

    #[test]
    fn random_data_can_return_every_item_including_the_last() {
        let items = ["a", "b", "c", "d"];
        let seen: BTreeSet<&str> = (0..500)
            .map(|_| *random::random_data(&items).unwrap())
            .collect();
        assert_eq!(seen, BTreeSet::from(items));
    }

    #[test]
    fn random_data_works_without_clone() {
        struct NotClone(u8);
        let items = [NotClone(7)];
        assert_eq!(random::random_data(&items).map(|i| i.0), Some(7));
    }
}
