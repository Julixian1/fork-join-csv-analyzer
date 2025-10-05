use crate::model::Flight;
use csv::StringRecord;
use std::fs::File;

/// Procesa un archivo CSV de vuelos en **chunks** de tamaño `chunk_size`.
///
/// Cada chunk se pasa al closure `f` para su procesamiento, evitando cargar
/// todo el archivo en memoria.
///
/// # Parámetros
/// - `path`: Ruta al archivo CSV.
/// - `chunk_size`: Número máximo de vuelos por chunk.
/// - `f`: Closure que recibe un slice con los vuelos del chunk.
///
/// # Retorna
/// - `Ok(())` si el procesamiento fue exitoso.
/// - `Err` si ocurre un error de lectura o parseo del CSV.
pub fn process_csv_in_chunks<F>(
    path: &str,
    chunk_size: usize,
    mut f: F,
) -> Result<(), Box<dyn std::error::Error>>
where
    F: FnMut(&[Flight]),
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
