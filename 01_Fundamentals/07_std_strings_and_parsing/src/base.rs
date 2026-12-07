pub fn run() {
    let mut hello = String::from("Hello");
    let rust = "Rust".to_string();

    //-----------------------------------------------

    hello.push(' ');
    hello.push_str(&rust);
    hello.push('!');
    hello.push_str(" Rust is great! Rust is fast!");

    println!("{} Is empty: {}", hello, hello.is_empty());

    //-----------------------------------------------

    hello.replace_range(0..5, "Hi");
    println!("{} Is empty: {}", hello, hello.is_empty());

    hello = hello.replace("Hi", "Hello"); // Rust's replace() does not modify the original string. It returns a new allocated String.
    println!("{} Is empty: {}", hello, hello.is_empty());

    //-----------------------------------------------

    for c in hello.chars() {
        // Iterating over characters
        println!("{}", c);
    }

    for b in hello.bytes() {
        // Iterating over bytes
        println!("{}", b);
    }

    //-----------------------------------------------

    if hello.to_lowercase().contains("rust") {
        println!("Found!");
    }

    match hello.find("Rust") {
        Some(pos) => println!("Found at position: {}", pos),
        None => println!("Not found"),
    }

    for (pos, _) in hello.match_indices("Rust") {
        println!("Found at: {}", pos);
    }

    //-----------------------------------------------

    hello.clear();
    println!("{} Is empty: {}", hello, hello.is_empty());

    //-----------------------------------------------

    hello = String::from("Привет");

    println!(
        "Size: {} bytes, Lenth: {}",
        hello.len(),
        hello.chars().count()
    );
}
