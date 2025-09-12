mod model;
mod dataset;
mod transformations; 

use crate::dataset::read_flights_from_csv_parallel;
use crate::transformations::{average_arr_delay_by_airline_and_month, 
    airport_reliability,
    airport_connectivity,};
use crate::model::Flight;


fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = "data/CF2019_sample.csv"; 
    let flights: Vec<Flight> = read_flights_from_csv_parallel(path)?; 

    println!("Se cargaron {} vuelos", flights.len());
    
    let avg_delays = average_arr_delay_by_airline_and_month(&flights);
    for ((month, airline), avg_delay) in avg_delays.iter().take(10) {
        println!("Mes {} - Aerolínea {}: retraso promedio de llegada {:.2} min", month, airline, avg_delay);
    }

    let airport_scores = airport_reliability(&flights);
    println!("Aeropuertos más confiables (según score):");
    for (origin, avg_delay, cancel_rate, score) in airport_scores.iter().take(10) {
        println!(
            "{} - retraso promedio de salida: {:.2} min, tasa cancelación: {:.2}%, score: {:.2}",
            origin,
            avg_delay,
            cancel_rate * 100.0,
            score
        );
    }

    for flight in flights.iter().take(1) {
        println!(
            "{}-{}: {} -> {} por {}, retraso salida: {} min, retraso llegada: {} min, cancelado: {}",
            flight.year,
            flight.month,
            flight.origin,
            flight.dest,
            flight.marketing_airline,
            flight.dep_delay,
            flight.arr_delay,
            flight.cancelled, 
        );
    }

    let connectivity = airport_connectivity(&flights);
    println!("Aeropuertos con más destinos distintos:");
    for (origin, count) in connectivity.iter().take(10) {
        println!("{} - {} destinos distintos", origin, count);
    }

    Ok(())
}
