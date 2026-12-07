use std::net::UdpSocket;
use std::thread;
use std::time::Duration;

fn run_server() -> std::io::Result<()> {
    let socket = UdpSocket::bind("127.0.0.1:8080")?;

    let mut buffer = [0u8; 1024];
    /*
        0 - initial value.
        u8 - unsigned 8-bit integer (one byte)
        1024 - number of elements
    */

    loop {
        let (size, source) = socket.recv_from(&mut buffer)?;
        let message = String::from_utf8_lossy(&buffer[..size]);

        println!("UDP] received from {}: {}", source, message);
        socket.send_to(
            format!("UDP] echo from UDP server: {}", message).as_bytes(),
            source,
        )?;

        if message == "quit" {
            break;
        }
    }

    Ok(())
}

fn run_client(message: &str) -> std::io::Result<()> {
    let socket = UdpSocket::bind("127.0.0.1:0")?;

    socket.send_to(message.as_bytes(), "127.0.0.1:8080")?;

    let mut buffer = [0u8; 1024];
    let (size, _) = socket.recv_from(&mut buffer)?;
    println!(
        "UDP]    Response: {}",
        String::from_utf8_lossy(&buffer[..size])
    );

    Ok(())
}

pub fn run() {
    let server_thr = thread::spawn(|| run_server());
    thread::sleep(Duration::from_secs(1));

    run_client("udp data from client 1").unwrap();
    thread::sleep(Duration::from_secs(1));

    run_client("udp data from client 2").unwrap();
    thread::sleep(Duration::from_secs(1));

    run_client("udp data from client 3").unwrap();
    thread::sleep(Duration::from_secs(1));

    run_client("quit").unwrap();

    server_thr.join().unwrap().unwrap();
}
