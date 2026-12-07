use thiserror::Error;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    name: String,
    version: String,
    enabled: bool,
}

#[derive(Debug, Error)]
enum AppError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

fn load_config() -> Result<Config, AppError> {
    let text = std::fs::read_to_string("config.json")?;
    let config: Config = serde_json::from_str(&text)?;
    Ok(config)
}

pub fn run() {
    match load_config() {
        Ok(config) => println!("Config: {:?}", config),
        Err(error) => {
            println!("Error: {}", error);
        }
    }
}
