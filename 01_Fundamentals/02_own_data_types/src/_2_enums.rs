#[derive(Debug)]
enum Message {
    Quit,
    Write(String),
    Move { x: i32, y: i32 },
    Unknown,
}

pub fn run() {
    let msg = Message::Write(String::from("Hello, Rust!"));
    println!("enum: {:?}", msg);

    let msg = Message::Move { x: 10, y: 20 };
    println!("enum: {:?}", msg);

    let msg = Message::Quit;
    println!("enum: {:?}", msg);

    let msg = Message::Unknown;
    println!("enum: {:?}", msg);
}
