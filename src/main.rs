use std::fs;
use std::io::Read;
use serde::Deserialize;
use tokio::task;

mod monitor;
mod tasks;
mod learning;
mod physical_interface;

const WATERMARK: &str = "A product of Arifi Razzaq's genius.";

#[derive(Deserialize, Debug)]
struct Config {
    hydra: HydraConfig,
    targets: Vec<Target>,
}

#[derive(Deserialize, Debug)]
struct HydraConfig {
    interval: u64,
}

#[derive(Deserialize, Debug, Clone)]
struct Target {
    name: String,
    url: String,
    #[serde(rename = "type")]
    target_type: String,
}

#[tokio::main]
async fn main() {
    let mut file = fs::File::open("config.toml")
        .expect("Configuration file 'config.toml' not found.");
    let mut contents = String::new();
    file.read_to_string(&mut contents)
        .expect("Failed to read configuration file.");

    let config: Config = toml::from_str(&contents)
        .expect("Failed to parse configuration file.");

    println!("HYDRA V4 active. Awaiting tactical commands. {}", WATERMARK);
    println!("Monitoring interval: {} seconds", config.hydra.interval);
    
    physical_interface::initialize_hardware_interface();

    let mut handles = vec![];
    for target in config.targets {
        let handle = task::spawn(tasks::monitor_loop(
            target.name,
            target.url,
            config.hydra.interval,
        ));
        handles.push(handle);
    }

    for handle in handles {
        handle.await.expect("Task failed to complete.");
    }
}