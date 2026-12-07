fn apply<F>(value: i32, operation: F) -> i32
where
    F: Fn(i32) -> i32,
{
    operation(value)
}

fn main() {
    let multiplier = 10;
    let multiply = |x| x * multiplier;

    let value = multiply(5);
    println!("Result: {}", value);

    //--------------------------------------------------------------

    let name = String::from("Eugene");

    let print_name = || {
        // Fn closure traits
        // By default, Rust captures variables in the least restrictive way necessary.
        println!("{}", name); // capture by reference
    };

    print_name();
    println!("{}", name); // still accessible

    // Moving into a closure

    let print_name = move || {
        // FnOnce closure traits
        // The move keyword forces captured values to be moved into the closure
        println!("{}", name);
    };

    print_name();
    //println!("{}", name); // ERROR: name was moved

    let text = String::from("hello");

    let f = move || {
        // FnOnce closure traits
        drop(text);
    };

    f();

    //--------------------------------------------------------------
    // mutable capture

    let mut counter = 0;

    let mut increment = || {
        // FnMut closure traits
        counter += 1;
    };

    increment();
    increment();

    println!("{}", counter); // 2

    //--------------------------------------------------------------

    let result = apply(100, |x| x * 5);
    println!("{}", result);
}
