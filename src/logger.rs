use chrono::Utc;

pub fn log_event(message: &str) {
    println!("[{}] {}", Utc::now(), message);
}
