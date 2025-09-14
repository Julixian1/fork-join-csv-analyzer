use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use crate::model::Flight;

/// Calcula media y desviación estándar de retrasos por aerolínea y mes
pub fn partial_avg_delay(chunk: &[Flight]) -> HashMap<(u8, String), (f32, f32, u32)> {
    chunk.par_iter()
    .filter(|f| !f.cancelled)
    .fold(
        || HashMap::new(),
        |mut local, f| {
            let entry = local.entry((f.month, f.marketing_airline.clone()))
            .or_insert((0.0, 0.0, 0));
            entry.0 += f.arr_delay;          
            entry.1 += f.arr_delay.powi(2);  
            entry.2 += 1;                    
            local
        }
    )
    .reduce(
        || HashMap::new(),
        |mut a, b| {
            for ((month, airline), (sum, sum_sq, count)) in b {
                let e = a.entry((month, airline)).or_insert((0.0, 0.0, 0));
                e.0 += sum;
                e.1 += sum_sq;
                e.2 += count;
            }
            a
        }
    )
}

pub fn partial_reliability(chunk: &[Flight]) -> HashMap<String, (f32, u32, u32)> {
    chunk.par_iter()
    .fold(
        || HashMap::new(),
        |mut local, f| {
            let entry = local.entry(f.origin.clone()).or_insert((0.0, 0, 0));
            entry.0 += f.dep_delay;
            entry.1 += 1;
            if f.cancelled { entry.2 += 1; }
            local
        }
    )
    .reduce(
        || HashMap::new(),
        |mut a, b| {
            for (origin, (delay_sum, count, cancelled)) in b {
                let e = a.entry(origin).or_insert((0.0, 0, 0));
                e.0 += delay_sum;
                e.1 += count;
                e.2 += cancelled;
            }
            a
        }
    )
}

/// Calcula hashmap parcial de conectividad
pub fn partial_connectivity(chunk: &[Flight]) -> HashMap<String, HashSet<String>> {
    chunk.par_iter()
    .fold(
        || HashMap::new(),               
        |mut local, f| {                  
            local.entry(f.origin.clone()) 
                .or_insert_with(HashSet::new)
                .insert(f.dest.clone()); 
            local 
        }
    )
    .reduce(
        || HashMap::new(),               
        |mut a, b| {                     
            for (origin, dests) in b {  
                a.entry(origin)           
                    .or_insert_with(HashSet::new)
                    .extend(dests);     
            }
            a
        }
    )
}

/// Combina chunks parciales de retraso promedio por aerolínea y mes
pub fn combine_avg_arr_delay(
    partials: Vec<HashMap<(u8, String), (f32, f32, u32)>>
) -> Vec<((u8, String), f32, f32, u32)> { // key, media, std_dev, count
    let combined: HashMap<(u8, String), (f32, f32, u32)> = partials.into_par_iter()
    .reduce(
        || HashMap::new(),
        |mut a, b| {
            for (k, (sum, sum_sq, count)) in b {
                let e = a.entry(k).or_insert((0.0, 0.0, 0));
                e.0 += sum;
                e.1 += sum_sq;
                e.2 += count;
            }
            a
        }
    );

    let mut vec: Vec<_> = combined.into_iter()
        .map(|(key, (sum, sum_sq, count))| {
            let mean = sum / count as f32;
            let std_dev = (sum_sq / count as f32 - mean.powi(2)).sqrt();
            (key, mean, std_dev, count)
        })
        .collect();

    vec.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap()); // descendente por media
    vec
}

/// Combina chunks parciales de confiabilidad de aeropuertos
pub fn combine_airport_reliability(
    partials: Vec<HashMap<String, (f32, u32, u32)>>
) -> Vec<(String, f32, f32, f32)> {
    let combined: HashMap<String, (f32, u32, u32)> = partials.into_par_iter()
        .reduce(
            || HashMap::new(),
            |mut a, b| {
                for (origin, (delay_sum, count, cancelled)) in b {
                    let e = a.entry(origin).or_insert((0.0, 0, 0));
                    e.0 += delay_sum;
                    e.1 += count;
                    e.2 += cancelled;
                }
                a
            }
        );

    let mut out: Vec<_> = combined.into_iter()
        .map(|(origin, (delay_sum, count, cancelled))| {
            let avg_delay = delay_sum / count as f32;
            let cancel_rate = cancelled as f32 / count as f32;
            let score = avg_delay * 0.7 + cancel_rate * 100.0 * 0.3;
            (origin, avg_delay, cancel_rate, score)
        })
        .collect();

    out.sort_by(|a, b| a.3.partial_cmp(&b.3).unwrap_or(std::cmp::Ordering::Equal));
    out
}

/// Combina chunks parciales de conectividad de aeropuertos
pub fn combine_airport_connectivity(
    partials: Vec<HashMap<String, HashSet<String>>>
) -> Vec<(String, usize)> {
    let combined: HashMap<String, HashSet<String>> = partials.into_par_iter()
        .reduce(
            || HashMap::new(),
            |mut a, b| {
                for (origin, dests) in b {
                    a.entry(origin).or_insert_with(HashSet::new).extend(dests);
                }
                a
            }
        );

    let mut out: Vec<_> = combined.into_iter()
        .map(|(origin, dests)| (origin, dests.len()))
        .collect();

    out.sort_by(|a, b| b.1.cmp(&a.1)); 
    out
}
