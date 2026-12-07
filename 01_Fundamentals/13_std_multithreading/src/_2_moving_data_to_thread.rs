use std::thread;

pub fn run() {
    let message = String::from("Hello from Rust");

    let handle = thread::spawn(move || {
        println!("{}", message);
    });

    handle.join().unwrap();
}
