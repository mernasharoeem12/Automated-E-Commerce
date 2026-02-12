mod order;
mod inventory;
mod payment;
mod logger;

use order::Order;
use uuid::Uuid;

#[tokio::main]
async fn main() {
    let order = Order {
        id: Uuid::new_v4(),
        product_name: "Laptop".to_string(),
        quantity: 2,
        price_per_unit: 750.0,
    };

    logger::log_event("New order received.");

    if inventory::check_inventory(&order.product_name, order.quantity).await {
        if payment::process_payment(order.total_price()).await {
            inventory::update_inventory(&order.product_name, order.quantity).await;
            logger::log_event("Order completed successfully.");
        }
    } else {
        logger::log_event("Order failed: Not enough inventory.");
    }
}

