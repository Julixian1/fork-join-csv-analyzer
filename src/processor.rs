use crate::dataset::process_csv_in_chunks;
use crate::transformations::*;

pub const CHUNK_SIZE: usize = 100_000;

pub fn fork_join(csv_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut avg_delay_partials = Vec::new();
    let mut reliability_partials = Vec::new();
    let mut connectivity_partials = Vec::new();

    process_csv_in_chunks(csv_path, CHUNK_SIZE, |chunk| {
        avg_delay_partials.push(partial_avg_delay(chunk));
        reliability_partials.push(partial_reliability(chunk));
        connectivity_partials.push(partial_connectivity(chunk));
    })?;

    combine_avg_arr_delay(avg_delay_partials);
    combine_airport_reliability(reliability_partials);
    combine_airport_connectivity(connectivity_partials);

    Ok(())
}

