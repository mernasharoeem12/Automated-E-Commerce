pub async fn check_inventory(product: &str, quantity: u32) -> bool {
    println!("Checking inventory for {}...", product);
    quantity <= 10
}

pub async fn update_inventory(product: &str, quantity: u32) {
    println!("Inventory updated: {} units of {} deducted.", quantity, product);
}
