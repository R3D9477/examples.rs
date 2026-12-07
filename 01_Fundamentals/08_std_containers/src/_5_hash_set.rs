use std::collections::HashSet;

pub fn run() {
    // A HashSet stores values without duplicates.
    // C++ equivalent: std::unordered_set

    let mut numbers = HashSet::new();

    numbers.insert(10);
    numbers.insert(20);
    numbers.insert(10);

    println!("{:?}", numbers);

    if numbers.contains(&10) {
        println!("10 exists");
    }
}
