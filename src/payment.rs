use tokio::time::{sleep, Duration};

pub async fn process_payment(amount: f64) -> bool {
    println!("Processing payment of ${:.2}...", amount);
    sleep(Duration::from_secs(1)).await;
    println!("Payment successful.");
    true
}
