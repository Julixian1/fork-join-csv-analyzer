mod config;
mod dataset;
mod model;
mod processor;
mod transformations;

use config::Config;
use processor::{ForkJoinResult, fork_join};
use rayon::ThreadPoolBuilder;
use rayon::prelude::*;
use std::path::Path;

type AvgDelayVec = Vec<((u8, String), f32, f32, u32)>;
type ReliabilityVec = Vec<(String, f32, f32, f32)>;
type ConnectivityVec = Vec<(String, usize)>;

fn main() -> Result<(), Box<dyn std::error::Error + Send>> {
    let config = match Config::from_args() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("Error en argumentos: {}", err);
            std::process::exit(1);
        }
    };

    ThreadPoolBuilder::new()
        .num_threads(config.threads)
        .build_global()
        .unwrap();

    let datasets: Vec<String> = (config.from..=config.to)
        .map(|year| format!("{}/Combined_Flights_{}.csv", config.dir, year))
        .collect();

    let results: Vec<(String, ForkJoinResult)> = datasets
        .par_iter()
        .filter_map(|path| {
            let year = Path::new(path)
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.rsplit('_').next())
                .unwrap_or("unknown")
                .to_string();

            match fork_join(path) {
                Ok(res) => Some((year, res)),
                Err(e) => {
                    eprintln!("Error procesando {}: {}", path, e);
                    None
                }
            }
        })
        .collect();

    for (year, res) in results {
        println!("\n=== Resultados para el año {} ===", year);
        print_top_avg_delay(&res.avg_delay, 3);
        print_top_reliability(&res.reliability, 3);
        print_top_connectivity(&res.connectivity, 3);
    }

    Ok(())
}

/// Imprime el Top `top` de aerolíneas por promedio de retraso.
fn print_top_avg_delay(data: &AvgDelayVec, top: usize) {
    println!("--- Top {} aerolíneas/mes por promedio de retraso ---", top);
    for (key, mean, std_dev, count) in data.iter().take(top) {
        println!(
            "Mes {} - Aerolínea {}: promedio {:.2} min, desviación {:.2}, vuelos {}",
            key.0, key.1, mean, std_dev, count
        );
    }
}

/// Imprime el Top `top` de aeropuertos por confiabilidad.
fn print_top_reliability(data: &ReliabilityVec, top: usize) {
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
fn print_top_connectivity(data: &ConnectivityVec, top: usize) {
    println!(
        "\n--- Top {} aeropuertos por conectividad (número de destinos) ---",
        top
    );
    for (origin, count) in data.iter().take(top) {
        println!("{}: {} destinos", origin, count);
    }
}
