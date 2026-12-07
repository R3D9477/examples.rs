use std::collections::HashMap;
use std::rc::Rc;

struct Config {
    port: u16,
    hostname: String,
    env: String,
}

struct Service {
    name: String,
    config: Rc<Config>,
}

fn start_server(config: Rc<Config>) {
    println!("Starting server on {}:{}", config.hostname, config.port);
}

fn start_client(config: Rc<Config>) {
    println!("Connecting to {}:{}", config.hostname, config.port);
}

pub fn run() {
    let config = Rc::new(Config {
        port: 8080,
        hostname: "localhost".into(),
        env: "production".into(),
    });

    start_server(Rc::clone(&config));
    start_client(Rc::clone(&config));

    println!("References: {}", Rc::strong_count(&config));

    let mut services = HashMap::new();

    services.insert(
        "http",
        Service {
            name: "HTTP".into(),
            config: Rc::clone(&config),
        },
    );

    services.insert(
        "database",
        Service {
            name: "Database".into(),
            config: Rc::clone(&config),
        },
    );

    println!("References: {}", Rc::strong_count(&config));

    for (key, service) in &services {
        println!("{}: {} ({})", key, service.name, service.config.env);
    }
}
