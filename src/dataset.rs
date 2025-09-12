use rayon::prelude::*;
use std::error::Error;
use std::fs::File;
use crate::model::Flight;

pub fn read_flights_from_csv_parallel(path: &str) -> Result<Vec<Flight>, Box<dyn Error>> {
    let file = File::open(path)?;
    let mut rdr = csv::Reader::from_reader(file);

    let flights: Vec<Flight> = rdr
        .records()
        .par_bridge()
        .filter_map(|r| {
            let r = r.ok()?;
            Some(Flight::new(
                r.get(16)?.parse().ok()?,
                r.get(18)?.parse().ok()?,
                r.get(21)?.to_string(),
                r.get(2)?.to_string(),
                r.get(3)?.to_string(),
                r.get(9).and_then(|s| s.parse().ok()).unwrap_or(0.0),
                r.get(11).and_then(|s| s.parse().ok()).unwrap_or(0.0),
                r.get(4).map(|s| s == "True")?,  
            ))
        })
        .collect();

    Ok(flights)
}

