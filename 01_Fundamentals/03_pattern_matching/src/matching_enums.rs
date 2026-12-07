enum Message {
    Quit,
    Write(String),
    Move { x: i32, y: i32 },
    Unknown,
}

fn process_message(msg: Message) {
    match msg {
        Message::Quit => println!("Quit message received"),
        Message::Write(text) => println!("Message: {}", text),
        Message::Move { x, y } => println!("Moving to: ({}, {})", x, y),
        _ => println!("Unknown message type"),
    }
}

pub fn run() {
    let msg1 = Message::Write(String::from("Hello, Rust!"));
    process_message(msg1);

    let msg2 = Message::Move { x: 10, y: 20 };
    process_message(msg2);

    let msg3 = Message::Quit;
    process_message(msg3);

    let msg4 = Message::Unknown;
    process_message(msg4);
}
