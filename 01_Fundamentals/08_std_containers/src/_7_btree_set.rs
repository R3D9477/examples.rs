use std::collections::BTreeSet;

pub fn run() {
    // BTreeSet is implemented as a balanced binary tree, so it keeps the elements in sorted order.
    // C++ equivalent: std::set

    let mut numbers = BTreeSet::new();

    numbers.insert(30);
    numbers.insert(10);
    numbers.insert(20);
    numbers.insert(10);

    for number in &numbers {
        println!("{}", number);
    }

    if numbers.contains(&10) {
        println!("10 exists");
    }
}
