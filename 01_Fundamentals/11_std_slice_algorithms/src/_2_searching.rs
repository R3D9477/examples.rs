pub fn run() {
    let numbers = [10, 20, 30, 40, 50];

    println!("{}", numbers.contains(&30)); // Check whether element exists, true

    println!("{:?}", numbers.binary_search(&30)); // Binary search (requires sorted data), Ok(2)

    println!("{}", numbers.starts_with(&[10, 20])); // true

    println!("{}", numbers.ends_with(&[100, 200])); // false
}
