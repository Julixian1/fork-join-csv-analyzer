use crate::dataset::process_csv_in_chunks;
use crate::transformations::*;

/// Tamaño de chunk usado para procesar los CSV.
pub const CHUNK_SIZE: usize = 100_000;

/// Resultados de un archivo CSV procesado
pub struct ForkJoinResult {
    pub avg_delay: Vec<((u8, String), f32, f32, u32)>,
    pub reliability: Vec<(String, f32, f32, f32)>,
    pub connectivity: Vec<(String, usize)>,
}

/// Procesa un archivo CSV completo usando el modelo Fork-Join.
/// Devuelve los resultados en estructuras.
pub fn fork_join(csv_path: &str) -> Result<ForkJoinResult, Box<dyn std::error::Error>> {
    let mut avg_delay_partials = Vec::new();
    let mut reliability_partials = Vec::new();
    let mut connectivity_partials = Vec::new();

    process_csv_in_chunks(csv_path, CHUNK_SIZE, |chunk| {
        avg_delay_partials.push(partial_avg_delay(chunk));
        reliability_partials.push(partial_reliability(chunk));
        connectivity_partials.push(partial_connectivity(chunk));
    })?;

    Ok(ForkJoinResult {
        avg_delay: combine_avg_arr_delay(avg_delay_partials),
        reliability: combine_airport_reliability(reliability_partials),
        connectivity: combine_airport_connectivity(connectivity_partials),
    })
}
