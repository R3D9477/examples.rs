pub fn run() {
    // it could be added conditions using if
    // the if after a pattern is called a match guard

    let number = 42;

    match number {
        n if n > 100 => println!("Very large"),
        n if n > 50 => println!("Large"),
        n if n > 0 => println!("Positive"),
        0 => println!("Zero"),
        _ => println!("Negative"),
    }
}
