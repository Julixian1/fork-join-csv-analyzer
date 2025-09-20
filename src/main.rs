mod model;
mod dataset;
mod transformations;
mod processor;

use rayon::ThreadPoolBuilder;
use rayon::prelude::*;
use processor::fork_join;

fn main() -> Result<(), Box<dyn std::error::Error + Send>> {
    let num_threads = 4;
    ThreadPoolBuilder::new().num_threads(num_threads).build_global().unwrap();

    let datasets = vec![
        "data/Combined_Flights_2019.csv",
        "data/Combined_Flights_2020.csv",
        "data/Combined_Flights_2021.csv",
        "data/Combined_Flights_2022.csv",
    ];

    datasets.par_iter().for_each(|path| {
        println!("\n=== Procesando archivo: {} ===", path);
        if let Err(e) = fork_join(path) {
            eprintln!("Error procesando {}: {}", path, e);
        }
    });

    Ok(())
}
