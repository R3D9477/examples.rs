pub fn run() {
    let number = 5;

    match number {
        1 => println!("The number is one"),
        2 => println!("The number is two"),
        3 => println!("The number is three"),
        4 => println!("The number is four"),
        5 => println!("The number is five"),
        _ => println!("The number is unknown"),
    }

    let text = match number {
        1 => "one",
        2 => "two",
        3 => "three",
        4 => "four",
        5 => "five",
        _ => "unknown",
    };

    println!("The number is: {}", text);

    match number {
        // Matching multiple values
        1 | 2 | 3 => println!("Small"),
        4 | 5 | 6 => println!("Medium"),
        7 | 8 | 9 => println!("Large"),
        _ => println!("Unknown"),
    }

    match number {
        // Matching ranges
        1..=3 => println!("Small"),
        4..=6 => println!("Medium"),
        7..=9 => println!("Large"),
        _ => println!("Outisde range"),
    }
}
