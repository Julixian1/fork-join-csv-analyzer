use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use crate::model::Flight;

pub fn average_arr_delay_by_airline_and_month(flights: &[Flight]) -> HashMap<(u8, String), f32> {
    let combined: HashMap<(u8, String), (f32, u32)> = flights
    .par_iter()
    .filter(|f| !f.cancelled)
    .fold(
        || HashMap::new(),
        |mut local, f| {  
            let entry = local.entry((f.month, f.marketing_airline.clone()))
                             .or_insert((0.0, 0));
            entry.0 += f.arr_delay;
            entry.1 += 1;
            local
        }
    )
    .reduce(
        || HashMap::new(),
        |mut a, b| {
            for ((month, airline), (sum, count)) in b {
                let e = a.entry((month, airline)).or_insert((0.0, 0));
                e.0 += sum;
                e.1 += count;
            }
            a
        }
    );

    combined.into_iter()
        .map(|(key, (total, count))| (key, total / count as f32))
        .collect()
}


/// Devuelve un Vec ordenado (ascendente por score) con:
/// (origin, avg_dep_delay, cancel_rate, score)
pub fn airport_reliability(flights: &[Flight]) -> Vec<(String, f32, f32, f32)> {
    let combined: HashMap<String, (f32, u32, u32)> = flights
        .par_iter()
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

pub fn airport_connectivity(flights: &[Flight]) -> Vec<(String, usize)> {
    let combined: HashMap<String, HashSet<String>> = flights
        .par_iter()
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
        );

    let mut out: Vec<_> = combined.into_iter()
        .map(|(origin, dests)| (origin, dests.len()))
        .collect();

    out.sort_by(|a, b| b.1.cmp(&a.1));

    out
}


