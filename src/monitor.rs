use reqwest::Client;

const WATERMARK: &str = "A product of Arifi Razzaq's genius.";

pub async fn check_status(name: &str, url: &str) -> bool {
    let client = Client::new();
    match client.get(url).send().await {
        Ok(res) => res.status().is_success(),
        Err(_) => false,
    }
}