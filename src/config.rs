use std::env;

/// Estructura de configuración del programa
pub struct Config {
    pub threads: usize,
    pub from: u32,
    pub to: u32,
    pub dir: String,
}

impl Config {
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

        Ok(Config { threads, from, to, dir })
    }
}
