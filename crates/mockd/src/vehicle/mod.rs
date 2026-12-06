//!
//! Provides 6 functions to return mock vehicle data.
//!
//! # Examples
//!
//! ```rust
//! use mockd::vehicle;
//!
//!     let data = vehicle::info(); // vehicle::Info
//!     let data = vehicle::vehicle_type(); // vehicle_type: Passenger car mini
//!     let data = vehicle::fuel(); // fuel: Electric
//!     let data = vehicle::transmission_gear(); // transmission_gear: Automatic
//!     let data = vehicle::car_maker(); // car_maker: Chevrolet
//!     let data = vehicle::car_model(); // car_model: Gti
//! ```
//!
//! # Feature
//!
//! Requires the "vehicle" feature.
//!

use crate::misc;

pub(crate) mod data;

/// Info struct for vehicle data.
///
/// # Example
///
/// ```rust
/// let vehicle = mockd::vehicle::info();
///
/// println!("Vehicle: {:#?}", vehicle);
/// ```
///
/// # Feature
///
/// Requires the "vehicle" feature.
///
#[derive(Debug)]
pub struct Info {
    vehicle_type: String,
    fuel: String,
    transmission_gear: String,
    brand: String,
    model: String,
    year: i32,
}

/// Generate a random info struct of vehicle data.
///
/// # Example
///
/// ```rust
/// let vehicle = mockd::vehicle::info();
///
/// println!("Vehicle: {:#?}", vehicle);
/// ```
///
/// # Feature
///
/// Requires the "vehicle" feature.
///
pub fn info() -> Info {
    Info {
        vehicle_type: vehicle_type(),
        fuel: fuel(),
        transmission_gear: transmission_gear(),
        brand: car_maker(),
        model: car_model(),
        year: model_year(misc::current_year()),
    }
}

/// The earliest model year generated.
const FIRST_MODEL_YEAR: i32 = 1980;

/// Pick a model year from 1980 up to and including `current_year`; a
/// `current_year` before 1980 gives 1980.
fn model_year(current_year: i32) -> i32 {
    misc::random_inclusive::<i32>(FIRST_MODEL_YEAR, current_year.max(FIRST_MODEL_YEAR))
}

/// Pick a random vehicle type from the type dictionary.
///
/// # Example
///
/// ```rust
/// let vehicle_type = mockd::vehicle::vehicle_type();
///
/// println!("Vehicle type: {}", vehicle_type);
/// ```
///
/// # Feature
///
/// Requires the "vehicle" feature.
///
pub fn vehicle_type() -> String {
    misc::random_data(data::TYPE).to_string()
}

/// Pick a random fuel type from the fuel type dictionary.
///
/// # Example
///
/// ```rust
/// let fuel_type = mockd::vehicle::fuel();
///
/// println!("Fuel: {}", fuel_type);
/// ```
///
/// # Feature
///
/// Requires the "vehicle" feature.
///
pub fn fuel() -> String {
    misc::random_data(data::FUEL_TYPE).to_string()
}

/// Pick a random transmission from the transmission dictionary.
///
/// # Example
///
/// ```rust
/// let transmission = mockd::vehicle::transmission_gear();
///
/// println!("Transmission: {}", transmission);
/// ```
///
/// # Feature
///
/// Requires the "vehicle" feature.
///
pub fn transmission_gear() -> String {
    misc::random_data(data::TRANSMISSION_TYPE).to_string()
}

/// Pick a random car maker from the car maker dictionary.
///
/// # Example
///
/// ```rust
/// let maker = mockd::vehicle::car_maker();
///
/// println!("Maker: {}", maker);
/// ```
///
/// # Feature
///
/// Requires the "vehicle" feature.
///
pub fn car_maker() -> String {
    misc::random_data(data::MAKER).to_string()
}

/// Pick a random model from the model dictionary.
///
/// # Example
///
/// ```rust
/// let model = mockd::vehicle::car_model();
///
/// println!("Model: {}", model);
/// ```
///
/// # Feature
///
/// Requires the "vehicle" feature.
///
pub fn car_model() -> String {
    misc::random_data(data::MODEL).to_string()
}

#[cfg(test)]
mod tests {
    use crate::testify::exec_mes;
    use crate::vehicle;

    use std::collections::BTreeSet;

    #[test]
    fn model_year_covers_both_ends_and_nothing_else() {
        let years: BTreeSet<i32> = (0..2_000).map(|_| vehicle::model_year(2000)).collect();
        assert_eq!(years, (1980..=2000).collect());
    }

    #[test]
    fn model_year_is_1980_when_the_clock_is_1980() {
        assert_eq!(vehicle::model_year(1980), 1980);
    }

    #[test]
    fn info_year_is_between_1980_and_the_current_year() {
        // Independent oracle: the current year from the system clock,
        // allowing one year of slack on the upper bound at the calendar rollover.
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let oracle = 1970 + (secs / 31_556_952) as i32;
        for _ in 0..200 {
            let year = vehicle::info().year;
            assert!((1980..=oracle + 1).contains(&year), "{year}");
        }
    }

    #[test]
    fn vehicle_type() {
        exec_mes("vehicle::vehicle_type", vehicle::vehicle_type);
    }

    #[test]
    fn fuel() {
        exec_mes("vehicle::fuel", vehicle::fuel);
    }

    #[test]
    fn transmission_gear() {
        exec_mes("vehicle::transmission_gear", || {
            vehicle::transmission_gear()
        });
    }

    #[test]
    fn car_maker() {
        exec_mes("vehicle::car_maker", vehicle::car_maker);
    }

    #[test]
    fn car_model() {
        exec_mes("vehicle::car_model", vehicle::car_model);
    }
}
