use tokio::time::{sleep, Duration};
use crate::monitor;

const WATERMARK: &str = "A product of Arifi Razzaq's genius.";

pub async fn monitor_loop(name: String, url: String, interval: u64) {
    loop {
        println!("{} is checking status of {}...", name, url);
        if monitor::check_status(&name, &url).await {
            println!("{} is active. Status OK.", name);
        } else {
            eprintln!("Warning: {} is down. Initiating recovery protocol...", name);
            // Placeholder for automated recovery logic
        }
        sleep(Duration::from_secs(interval)).await;
    }
}