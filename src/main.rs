mod model;
mod dataset;
mod transformations;
mod processor;

use rayon::ThreadPoolBuilder;
use processor::fork_join;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let num_threads = 4;
    ThreadPoolBuilder::new().num_threads(num_threads).build_global().unwrap();

    let datasets = vec![
        "data/Combined_Flights_2019.csv",
        "data/Combined_Flights_2020.csv",
    ];

    for path in datasets {
        println!("\n=== Procesando archivo: {} ===", path);
        fork_join(path)?;
    }

    Ok(())
}
