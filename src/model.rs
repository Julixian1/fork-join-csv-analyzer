#[derive(Debug, Clone)]
pub struct Flight {
    pub year: u16,
    pub month: u8,
    pub marketing_airline: String,
    pub origin: String,
    pub dest: String,
    pub dep_delay: f32,
    pub arr_delay: f32,
    pub cancelled: bool, 
}

impl Flight {
    pub fn new(
        year: u16,
        month: u8,
        marketing_airline: String,
        origin: String,
        dest: String,
        dep_delay: f32,
        arr_delay: f32,
        cancelled: bool,
    ) -> Self {
        Flight {
            year,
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
