use crate::model::Flight;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};

/// Calcula media y desviación estándar de retrasos por aerolínea y mes.
///
/// # Parámetros
/// - `chunk`: Slice de vuelos (`&[Flight]`) a procesar.
///
/// # Retorna
/// Un `HashMap` donde la clave es `(mes, aerolínea)` y el valor es `(suma de retrasos, suma de cuadrados, cantidad de vuelos)`.
pub fn partial_avg_delay(chunk: &[Flight]) -> HashMap<(u8, String), (f32, f32, u32)> {
    chunk
        .par_iter()
        .filter(|f| !f.cancelled)
        .fold(
            || HashMap::new(),
            |mut local, f| {
                let entry = local
                    .entry((f.month, f.marketing_airline.clone()))
                    .or_insert((0.0, 0.0, 0));
                entry.0 += f.arr_delay;
                entry.1 += f.arr_delay.powi(2);
                entry.2 += 1;
                local
            },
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
            },
        )
}

/// Calcula la confiabilidad parcial de aeropuertos.
///
/// # Parámetros
/// - `chunk`: Slice de vuelos (`&[Flight]`) a procesar.
///
/// # Retorna
/// Un `HashMap` donde la clave es el aeropuerto de origen y el valor es `(suma de retrasos, cantidad de vuelos, cantidad cancelados)`.
pub fn partial_reliability(chunk: &[Flight]) -> HashMap<String, (f32, u32, u32)> {
    chunk
        .par_iter()
        .fold(
            || HashMap::new(),
            |mut local, f| {
                let entry = local.entry(f.origin.clone()).or_insert((0.0, 0, 0));
                entry.0 += f.dep_delay;
                entry.1 += 1;
                if f.cancelled {
                    entry.2 += 1;
                }
                local
            },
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
            },
        )
}

/// Calcula la conectividad parcial de aeropuertos.
///
/// # Parámetros
/// - `chunk`: Slice de vuelos (`&[Flight]`) a procesar.
///
/// # Retorna
/// Un `HashMap` donde la clave es el aeropuerto de origen y el valor es un `HashSet` con los destinos alcanzables.
pub fn partial_connectivity(chunk: &[Flight]) -> HashMap<String, HashSet<String>> {
    chunk
        .par_iter()
        .fold(
            || HashMap::new(),
            |mut local, f| {
                local
                    .entry(f.origin.clone())
                    .or_insert_with(HashSet::new)
                    .insert(f.dest.clone());
                local
            },
        )
        .reduce(
            || HashMap::new(),
            |mut a, b| {
                for (origin, dests) in b {
                    a.entry(origin).or_insert_with(HashSet::new).extend(dests);
                }
                a
            },
        )
}

/// Combina múltiples resultados parciales de retrasos promedio por aerolínea y mes.
///
/// # Parámetros
/// - `partials`: Vector de `HashMap` parciales generados por `partial_avg_delay`.
///
/// # Retorna
/// Un vector de tuplas `((mes, aerolínea), promedio, desviación estándar, cantidad de vuelos)` ordenado por promedio descendente.
pub fn combine_avg_arr_delay(
    partials: Vec<HashMap<(u8, String), (f32, f32, u32)>>,
) -> Vec<((u8, String), f32, f32, u32)> {
    // key, media, std_dev, count
    let combined: HashMap<(u8, String), (f32, f32, u32)> = partials.into_par_iter().reduce(
        || HashMap::new(),
        |mut a, b| {
            for (k, (sum, sum_sq, count)) in b {
                let e = a.entry(k).or_insert((0.0, 0.0, 0));
                e.0 += sum;
                e.1 += sum_sq;
                e.2 += count;
            }
            a
        },
    );

    let mut vec: Vec<_> = combined
        .into_iter()
        .map(|(key, (sum, sum_sq, count))| {
            let mean = sum / count as f32;
            let std_dev = (sum_sq / count as f32 - mean.powi(2)).sqrt();
            (key, mean, std_dev, count)
        })
        .collect();

    vec.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap()); // descendente por media
    vec
}

/// Combina múltiples resultados parciales de confiabilidad de aeropuertos.
///
/// # Parámetros
/// - `partials`: Vector de `HashMap` parciales generados por `partial_reliability`.
///
/// # Retorna
/// Un vector de tuplas `(aeropuerto, promedio retraso, tasa cancelación, score)` ordenado por score ascendente.
pub fn combine_airport_reliability(
    partials: Vec<HashMap<String, (f32, u32, u32)>>,
) -> Vec<(String, f32, f32, f32)> {
    let combined: HashMap<String, (f32, u32, u32)> = partials.into_par_iter().reduce(
        || HashMap::new(),
        |mut a, b| {
            for (origin, (delay_sum, count, cancelled)) in b {
                let e = a.entry(origin).or_insert((0.0, 0, 0));
                e.0 += delay_sum;
                e.1 += count;
                e.2 += cancelled;
            }
            a
        },
    );

    let mut out: Vec<_> = combined
        .into_iter()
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

/// Combina múltiples resultados parciales de conectividad de aeropuertos.
///
/// # Parámetros
/// - `partials`: Vector de `HashMap` parciales generados por `partial_connectivity`.
///
/// # Retorna
/// Un vector de tuplas `(aeropuerto, número de destinos)` ordenado por número de destinos descendente.
pub fn combine_airport_connectivity(
    partials: Vec<HashMap<String, HashSet<String>>>,
) -> Vec<(String, usize)> {
    let combined: HashMap<String, HashSet<String>> = partials.into_par_iter().reduce(
        || HashMap::new(),
        |mut a, b| {
            for (origin, dests) in b {
                a.entry(origin).or_insert_with(HashSet::new).extend(dests);
            }
            a
        },
    );

    let mut out: Vec<_> = combined
        .into_iter()
        .map(|(origin, dests)| (origin, dests.len()))
        .collect();

    out.sort_by(|a, b| b.1.cmp(&a.1));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_flights() -> Vec<Flight> {
        vec![
            Flight::new(
                1,
                "AA".to_string(),
                "JFK".to_string(),
                "LAX".to_string(),
                10.0,
                2.0,
                false,
            ),
            Flight::new(
                1,
                "AA".to_string(),
                "JFK".to_string(),
                "SFO".to_string(),
                5.0,
                3.0,
                false,
            ),
            Flight::new(
                1,
                "AA".to_string(),
                "JFK".to_string(),
                "MIA".to_string(),
                0.0,
                4.0,
                false,
            ),
            Flight::new(
                2,
                "DL".to_string(),
                "ATL".to_string(),
                "ORD".to_string(),
                1.0,
                1.0,
                false,
            ),
            Flight::new(
                2,
                "DL".to_string(),
                "ATL".to_string(),
                "DFW".to_string(),
                2.0,
                3.0,
                true,
            ),
            Flight::new(
                2,
                "DL".to_string(),
                "ATL".to_string(),
                "SEA".to_string(),
                0.0,
                5.0,
                false,
            ),
            Flight::new(
                1,
                "UA".to_string(),
                "SFO".to_string(),
                "LAX".to_string(),
                0.0,
                2.0,
                false,
            ),
            Flight::new(
                1,
                "UA".to_string(),
                "SFO".to_string(),
                "MIA".to_string(),
                1.0,
                3.0,
                false,
            ),
        ]
    }

    #[test]
    fn test_partial_and_combine_connectivity() {
        let flights = sample_flights();
        let partial = partial_connectivity(&flights);
        let combined = combine_airport_connectivity(vec![partial]);

        let jfk = combined.iter().find(|(origin, _)| origin == "JFK").unwrap();
        assert_eq!(jfk.1, 3);

        let atl = combined.iter().find(|(origin, _)| origin == "ATL").unwrap();
        assert_eq!(atl.1, 3);
    }

    #[test]
    fn test_multiple_chunks_avg_delay_with_manual_check() {
        let chunk1 = vec![
            Flight::new(
                1,
                "AA".to_string(),
                "JFK".to_string(),
                "LAX".to_string(),
                2.0,
                3.0,
                false,
            ),
            Flight::new(
                1,
                "AA".to_string(),
                "JFK".to_string(),
                "SFO".to_string(),
                4.0,
                5.0,
                false,
            ),
        ];
        let chunk2 = vec![
            Flight::new(
                1,
                "AA".to_string(),
                "JFK".to_string(),
                "MIA".to_string(),
                1.0,
                2.0,
                false,
            ),
            Flight::new(
                2,
                "DL".to_string(),
                "ATL".to_string(),
                "ORD".to_string(),
                3.0,
                4.0,
                false,
            ),
        ];

        let partials_avg = vec![partial_avg_delay(&chunk1), partial_avg_delay(&chunk2)];
        let combined_avg = combine_avg_arr_delay(partials_avg);

        let aa_entry = combined_avg
            .iter()
            .find(|(k, _, _, _)| *k == (1, "AA".to_string()))
            .unwrap();

        let (_, mean, std_dev, count) = aa_entry;

        // Calculamos la media y desviación de los vuelos de AA mes 1
        let aa_delays = vec![3.0, 5.0, 2.0];
        let sum: f32 = aa_delays.iter().sum();
        let n = aa_delays.len() as f32;
        let sum_sq: f32 = aa_delays.iter().map(|x| x.powi(2)).sum();

        let expected_mean = sum / n;
        let variance = sum_sq / n - expected_mean.powi(2);
        let expected_std = variance.sqrt();

        assert_eq!(*count, 3);
        assert!((*mean - expected_mean).abs() < 1e-5);
        assert!((*std_dev - expected_std).abs() < 1e-3);
    }

    #[test]
    fn test_large_volume_parallel() {
        use rayon::prelude::*;

        let mut flights = Vec::new();
        for i in 0..50_000 {
            flights.push(Flight::new(
                (i % 12 + 1) as u8,
                if i % 2 == 0 {
                    "AA".to_string()
                } else {
                    "DL".to_string()
                },
                format!("AP{}", i % 100),
                format!("DST{}", i % 200),
                i as f32 % 10.0,
                i as f32 % 5.0,
                false,
            ));
        }

        let chunk_size = flights.len() / 4;
        let chunks: Vec<&[Flight]> = flights.chunks(chunk_size).collect();
        let partials: Vec<_> = chunks
            .par_iter()
            .map(|chunk| partial_avg_delay(chunk))
            .collect();

        let combined = combine_avg_arr_delay(partials);

        let keys: Vec<_> = combined.iter().map(|(k, _, _, _)| k.clone()).collect();
        assert!(keys.iter().any(|(_, airline)| *airline == "AA"));
        assert!(keys.iter().any(|(_, airline)| *airline == "DL"));
        assert!(keys.iter().any(|(month, _)| *month == 1));
        assert!(keys.iter().any(|(month, _)| *month == 12));

        let total_count: u32 = combined.iter().map(|(_, _, _, count)| *count).sum();
        assert_eq!(total_count, flights.len() as u32);
    }

    #[test]
    fn test_multiple_chunks_reliability() {
        let chunk1 = vec![
            Flight::new(
                1,
                "AA".to_string(),
                "JFK".to_string(),
                "LAX".to_string(),
                2.0,
                3.0,
                true,
            ),
            Flight::new(
                1,
                "AA".to_string(),
                "JFK".to_string(),
                "SFO".to_string(),
                4.0,
                5.0,
                false,
            ),
        ];
        let chunk2 = vec![
            Flight::new(
                2,
                "DL".to_string(),
                "ATL".to_string(),
                "ORD".to_string(),
                1.0,
                2.0,
                false,
            ),
            Flight::new(
                2,
                "DL".to_string(),
                "ATL".to_string(),
                "DFW".to_string(),
                3.0,
                4.0,
                true,
            ),
        ];

        let partials = vec![partial_reliability(&chunk1), partial_reliability(&chunk2)];
        let combined = combine_airport_reliability(partials);

        let jfk = combined
            .iter()
            .find(|(origin, _, _, _)| origin == "JFK")
            .unwrap();
        assert!(jfk.1 >= 2.0);
        assert!(jfk.2 > 0.0);
    }

    #[test]
    fn test_parallel_chunks_reliability() {
        use rayon::prelude::*;

        let flights: Vec<Flight> = (0..1000)
            .map(|i| {
                Flight::new(
                    (i % 12 + 1) as u8,
                    if i % 2 == 0 {
                        "AA".to_string()
                    } else {
                        "DL".to_string()
                    },
                    format!("AP{}", i % 10),
                    format!("DST{}", i % 20),
                    i as f32 % 10.0,
                    i as f32 % 5.0,
                    i % 15 == 0,
                )
            })
            .collect();

        let chunk_size = flights.len() / 4;
        let chunks: Vec<_> = flights.chunks(chunk_size).collect();
        let partials: Vec<_> = chunks
            .par_iter()
            .map(|chunk| partial_reliability(chunk))
            .collect();

        let combined = combine_airport_reliability(partials);
        assert!(
            combined
                .iter()
                .any(|(origin, _, _, _)| origin.starts_with("AP"))
        );
        assert!(
            combined
                .iter()
                .all(|(_, avg_delay, _, _)| *avg_delay >= 0.0)
        );
        assert!(
            combined
                .iter()
                .all(|(_, _, cancel_rate, _)| *cancel_rate <= 1.0)
        );
        let max_expected_score = 10.0 * 0.7 + 30.0;
        assert!(
            combined
                .iter()
                .all(|(_, _, _, score)| *score <= max_expected_score)
        );
    }
}
