use std::env;

/// Estructura que contiene la configuración del programa.
///
/// Se utiliza para almacenar:
/// - `threads`: número de hilos a usar.
/// - `from`: año inicial del rango a procesar.
/// - `to`: año final del rango a procesar.
/// - `dir`: directorio donde se encuentran los archivos CSV.
pub struct Config {
    /// Número de hilos para procesamiento concurrente.
    pub threads: usize,
    /// Año inicial del rango de datos a procesar.
    pub from: u32,
    /// Año final del rango de datos a procesar.
    pub to: u32,
    /// Directorio que contiene los archivos CSV.
    pub dir: String,
}

impl Config {
    /// Crea una configuración a partir de los argumentos de línea de comando.
    ///
    /// # Uso
    ///
    /// ```text
    /// <programa> <threads> <from_year> <to_year> [dir]
    /// ```
    ///
    /// # Arguments
    ///
    /// * `threads` - Número de hilos a utilizar.
    /// * `from_year` - Año inicial a procesar.
    /// * `to_year` - Año final a procesar.
    /// * `dir` (opcional) - Directorio de los CSV. Por defecto `"data"`.
    ///
    /// # Returns
    ///
    /// * `Ok(Config)` si los argumentos son válidos.
    /// * `Err(String)` si hay argumentos faltantes o no válidos.
    pub fn from_args() -> Result<Self, String> {
        let args: Vec<String> = env::args().collect();

        if args.len() < 4 {
            return Err(format!(
                "Uso: {} <threads> <from_year> <to_year> [dir]",
                args[0]
            ));
        }

        let threads = args[1].parse::<usize>().map_err(|_| "threads inválido")?;
        let from = args[2].parse::<u32>().map_err(|_| "from inválido")?;
        let to = args[3].parse::<u32>().map_err(|_| "to inválido")?;
        let dir = if args.len() > 4 {
            args[4].clone()
        } else {
            "data".to_string()
        };

        Ok(Config {
            threads,
            from,
            to,
            dir,
        })
    }
}
