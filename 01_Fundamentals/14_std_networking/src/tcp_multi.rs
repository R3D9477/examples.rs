use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    let mut buffer = [0u8; 1024];

    let size = stream.read(&mut buffer)?;

    println!("Received: {}", String::from_utf8_lossy(&buffer[..size]));

    stream.write_all(b"Hello from Rust server!")?;

    println!("Client handled by thread: {:?}", thread::current().id());

    Ok(())
}

fn run_server(max_clients: u32) -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8080")?;

    println!("Server listening on port 8080");

    let mut cc = 0;

    for stream in listener.incoming() {
        let stream = stream?;

        thread::spawn(move || {
            if let Err(e) = handle_client(stream) {
                eprintln!("Client error: {}", e);
            }
        });

        cc += 1;

        if cc >= max_clients {
            break;
        }
    }

    Ok(())
}

fn run_client(id: u32) -> std::io::Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:8080")?;

    stream.write_all(format!("Hello from Rust client id:{}!", id).as_bytes())?;

    let mut buffer = [0u8; 1024];

    let size = stream.read(&mut buffer)?;

    println!(
        "    Client {}, Server response: {}",
        id,
        String::from_utf8_lossy(&buffer[..size])
    );

    Ok(())
}

pub fn run() {
    const MAX_CLIENTS: u32 = 5;

    let server_thr = thread::spawn(|| run_server(MAX_CLIENTS));
    thread::sleep(Duration::from_secs(1));

    let mut clients = vec![];

    for i in 0..MAX_CLIENTS {
        clients.push(thread::spawn(move || run_client(i)));
    }

    for c in clients {
        c.join().unwrap().unwrap();
    }

    server_thr.join().unwrap().unwrap();
}
