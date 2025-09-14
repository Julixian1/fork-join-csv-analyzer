use std::fs::File;
use csv::StringRecord;
use crate::model::Flight;

/// Procesa el CSV en chunks de tamaño `chunk_size` y aplica un closure a cada chunk.
/// Esto evita cargar todo en memoria.
pub fn process_csv_in_chunks<F>(
    path: &str,
    chunk_size: usize,
    mut f: F
) -> Result<(), Box<dyn std::error::Error>>
where
    F: FnMut(&[Flight])
{
    let file = File::open(path)?;
    let mut rdr = csv::Reader::from_reader(file);
    let mut chunk = Vec::with_capacity(chunk_size);

    for record in rdr.records() {
        let r: StringRecord = record?;
        if let Some(flight) = parse_flight(&r) {
            chunk.push(flight);
        }

        if chunk.len() >= chunk_size {
            f(&chunk); 
            chunk.clear();
        }
    }

    if !chunk.is_empty() {
        f(&chunk); // procesamos el último chunk
    }

    Ok(())
}


fn parse_flight(r: &StringRecord) -> Option<Flight> {
    Some(Flight::new(
        r.get(18)?.parse().ok()?,
        r.get(21)?.to_string(),
        r.get(2)?.to_string(),
        r.get(3)?.to_string(),
        r.get(9).and_then(|s| s.parse().ok()).unwrap_or(0.0),
        r.get(11).and_then(|s| s.parse().ok()).unwrap_or(0.0),
        r.get(4).map(|s| s == "True")?,
    ))
}
