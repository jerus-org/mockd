//! Seeding makes the generators repeat their output on the same thread.

#![cfg(all(
    feature = "address",
    feature = "colour",
    feature = "internet",
    feature = "password",
    feature = "payment",
    feature = "person",
    feature = "random-bool",
    feature = "unique",
    feature = "vehicle"
))]

use mockd::{address, bool_rand, colour, internet, password, payment, person, random, unique};

fn bundle() -> Vec<String> {
    vec![
        password::generate(true, true, true, 24),
        address::street(),
        address::latitude().to_string(),
        colour::hex(),
        internet::ipv6_address(),
        internet::mac_address(),
        payment::credit_card_number(),
        person::ssn(),
        bool_rand::bool().to_string(),
        unique::uuid_v4(),
        mockd::name::full(),
    ]
}

#[test]
fn the_same_seed_repeats_every_generator() {
    random::seed(7);
    let first = bundle();
    random::seed(7);
    assert_eq!(first, bundle());
}

#[test]
fn different_seeds_give_different_data() {
    random::seed(7);
    let first = bundle();
    random::seed(8);
    assert_ne!(first, bundle());
}

#[test]
fn unseeded_runs_differ() {
    assert_ne!(bundle(), bundle());
}

#[test]
fn each_thread_repeats_its_own_seed() {
    random::seed(7);
    let first = bundle();
    let other = std::thread::spawn(|| {
        random::seed(7);
        bundle()
    })
    .join()
    .unwrap();
    random::seed(7);
    assert_eq!(first, other);
    assert_eq!(first, bundle());
}

#[test]
fn unseed_returns_to_unrepeatable_data() {
    random::seed(7);
    let seeded = bundle();
    random::unseed();
    let first = bundle();
    random::unseed();
    let second = bundle();
    assert_ne!(first, second);
    assert_ne!(seeded, first);
    random::seed(7);
    assert_eq!(seeded, bundle());
}
