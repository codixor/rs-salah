//! Qibla bearing and distance from a few cities.
//!
//! ```text
//! cargo run --example qibla
//! ```

use rs_salah::{Coordinates, qibla};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cities = [
        ("London", 51.5074, -0.1278),
        ("New York", 40.7128, -74.0060),
        ("Jakarta", -6.2088, 106.8456),
        ("Tunis", 36.8065, 10.1815),
    ];
    for (name, lat, lon) in cities {
        let coords = Coordinates::new(lat, lon)?;
        match qibla(&coords) {
            Some(q) => println!(
                "{name:<10} {:6.2}° from true north, {:7.0} km",
                q.bearing_deg, q.distance_km
            ),
            None => println!("{name:<10} at the Kaaba"),
        }
    }
    Ok(())
}
