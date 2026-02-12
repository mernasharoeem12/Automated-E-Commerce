use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct Order {
    pub id: Uuid,
    pub product_name: String,
    pub quantity: u32,
    pub price_per_unit: f64,
}

impl Order {
    pub fn total_price(&self) -> f64 {
        self.quantity as f64 * self.price_per_unit
    }
}
