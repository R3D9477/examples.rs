use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

fn run_server() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080")?;

    println!("Server listening on port 8080");

    for stream in listener.incoming() {
        let mut stream = stream?;

        let mut buffer = [0u8; 1024];

        let size = stream.read(&mut buffer)?;

        println!("Received: {}", String::from_utf8_lossy(&buffer[..size]));

        stream.write_all(b"Hello from Rust server!")?;

        break; // Stop accepting connections
    }

    Ok(())
}

fn run_client() -> std::io::Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:8080")?;

    stream.write_all(b"Hello from Rust client!")?;

    let mut buffer = [0u8; 1024];

    let size = stream.read(&mut buffer)?;

    println!(
        "Server response: {}",
        String::from_utf8_lossy(&buffer[..size])
    );

    Ok(())
}

pub fn run() {
    let server_thr = thread::spawn(|| run_server());
    thread::sleep(Duration::from_secs(1));

    let client_thr = thread::spawn(|| run_client());

    server_thr.join().unwrap().unwrap();
    client_thr.join().unwrap().unwrap();
}
