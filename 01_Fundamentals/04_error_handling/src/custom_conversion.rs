use std::io;

#[derive(Debug)]
enum AppError {
    Io(io::Error),
}

impl From<io::Error> for AppError {
    fn from(error: io::Error) -> Self {
        AppError::Io(error)
    }
}

fn read_config() -> Result<String, io::Error> {
    // Simulate reading a configuration file
    let config_content = "config data";
    Ok(config_content.to_string())
}

fn load_config() -> Result<String, AppError> {
    let config = read_config()?;
    Ok(config)
}

pub fn run() {
    match load_config() {
        Ok(config) => println!("Config: {}", config),
        Err(AppError::Io(error)) => {
            println!("IO Error: {}", error);
        }
    }
}
