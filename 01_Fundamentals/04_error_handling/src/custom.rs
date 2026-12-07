#[derive(Debug)]
enum AppError {
    FileNotFound(String),
    InvalidPort(u16),
    Network(String),
}

fn validate_port(port: u16) -> Result<(), AppError> {
    if port == 0 {
        Err(AppError::InvalidPort(port))
    } else {
        Ok(())
    }
}

pub fn run() {
    match validate_port(0) {
        Ok(()) => println!("Valid"),
        Err(AppError::InvalidPort(port)) => {
            println!("Invalid port: {}", port);
        }
        _ => {}
    }
}
