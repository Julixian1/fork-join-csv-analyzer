/// Representa un vuelo con información relevante para análisis de retrasos.
///
/// Contiene datos del mes, aerolínea, aeropuertos de origen y destino,
/// retrasos de salida y llegada, y estado de cancelación.
#[derive(Debug, Clone)]
pub struct Flight {
    /// Mes en que se realizó el vuelo (1 = enero, 12 = diciembre).
    pub month: u8,
    /// Aerolínea operativa (*Marketing Airline*).
    pub marketing_airline: String,
    /// Código del aeropuerto de origen.
    pub origin: String,
    /// Código del aeropuerto de destino.
    pub dest: String,
    /// Retraso de salida en minutos (puede ser negativo si salió antes).
    pub dep_delay: f32,
    /// Retraso de llegada en minutos (puede ser negativo si llegó antes).
    pub arr_delay: f32,
    /// Indica si el vuelo fue cancelado.
    pub cancelled: bool,
}

impl Flight {
    /// Crea un nuevo `Flight` con los datos proporcionados.
    ///
    /// # Arguments
    ///
    /// * `month` - Mes del vuelo (1-12).
    /// * `marketing_airline` - Aerolínea operativa.
    /// * `origin` - Código del aeropuerto de origen.
    /// * `dest` - Código del aeropuerto de destino.
    /// * `dep_delay` - Retraso en salida en minutos.
    /// * `arr_delay` - Retraso en llegada en minutos.
    /// * `cancelled` - Estado de cancelación del vuelo.
    ///
    /// # Returns
    ///
    /// Un struct `Flight` inicializado con los valores proporcionados.
    ///
    /// # Example
    ///
    /// ```
    /// let vuelo = Flight::new(5, "AA".to_string(), "JFK".to_string(), "LAX".to_string(), 10.0, 15.0, false);
    /// assert_eq!(vuelo.month, 5);
    /// ```
    pub fn new(
        month: u8,
        marketing_airline: String,
        origin: String,
        dest: String,
        dep_delay: f32,
        arr_delay: f32,
        cancelled: bool,
    ) -> Self {
        Flight {
            month,
            marketing_airline,
            origin,
            dest,
            dep_delay,
            arr_delay,
            cancelled,
        }
    }
}
