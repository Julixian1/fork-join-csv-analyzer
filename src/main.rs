mod config;
mod dataset;
mod model;
mod processor;
mod transformations;

use config::Config;
use processor::fork_join;
use rayon::ThreadPoolBuilder;
use rayon::prelude::*;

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

    datasets.par_iter().for_each(|path| {
        println!("\n=== Procesando archivo: {} ===", path);
        if let Err(e) = fork_join(path) {
            eprintln!("Error procesando {}: {}", path, e);
        }
    });

    Ok(())
}
