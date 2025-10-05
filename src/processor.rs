use crate::dataset::process_csv_in_chunks;
use crate::transformations::*;

/// Tamaño de chunk usado para procesar los CSV.
pub const CHUNK_SIZE: usize = 100_000;

/// Procesa un archivo CSV completo usando el modelo Fork-Join.
///
/// # Parámetros
/// - `csv_path`: ruta al archivo CSV a procesar.
///
/// # Retorna
/// - `Ok(())` si el procesamiento se realiza correctamente.
/// - `Err` si ocurre algún error al leer o parsear el CSV.
pub fn fork_join(csv_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut avg_delay_partials = Vec::new();
    let mut reliability_partials = Vec::new();
    let mut connectivity_partials = Vec::new();

    process_csv_in_chunks(csv_path, CHUNK_SIZE, |chunk| {
        avg_delay_partials.push(partial_avg_delay(chunk));
        reliability_partials.push(partial_reliability(chunk));
        connectivity_partials.push(partial_connectivity(chunk));
    })?;

    let combined_avg_delay = combine_avg_arr_delay(avg_delay_partials);
    let combined_reliability = combine_airport_reliability(reliability_partials);
    let combined_connectivity = combine_airport_connectivity(connectivity_partials);

    print_top_avg_delay(&combined_avg_delay, 3);
    print_top_reliability(&combined_reliability, 3);
    print_top_connectivity(&combined_connectivity, 3);

    Ok(())
}

/// Imprime el Top `top` de aerolíneas por promedio de retraso.
fn print_top_avg_delay(data: &Vec<((u8, String), f32, f32, u32)>, top: usize) {
    println!("--- Top {} aerolíneas/mes por promedio de retraso ---", top);
    for (key, mean, std_dev, count) in data.iter().take(top) {
        println!(
            "Mes {} - Aerolínea {}: promedio {:.2} min, desviación {:.2}, vuelos {}",
            key.0, key.1, mean, std_dev, count
        );
    }
}

/// Imprime el Top `top` de aeropuertos por confiabilidad.
fn print_top_reliability(data: &Vec<(String, f32, f32, f32)>, top: usize) {
    println!(
        "\n--- Top {} aeropuertos por confiabilidad (score) ---",
        top
    );
    for (origin, avg_delay, cancel_rate, score) in data.iter().take(top) {
        println!(
            "{}: avg_delay {:.2} min, cancel_rate {:.2}%, score {:.2}",
            origin,
            avg_delay,
            cancel_rate * 100.0,
            score
        );
    }
}

/// Imprime el Top `top` de aeropuertos por conectividad.
fn print_top_connectivity(data: &Vec<(String, usize)>, top: usize) {
    println!(
        "\n--- Top {} aeropuertos por conectividad (número de destinos) ---",
        top
    );
    for (origin, count) in data.iter().take(top) {
        println!("{}: {} destinos", origin, count);
    }
}
