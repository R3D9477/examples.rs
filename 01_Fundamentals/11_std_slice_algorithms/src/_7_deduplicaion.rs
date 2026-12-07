pub fn run() {
    let mut numbers = vec![1, 1, 2, 2, 3, 3];

    numbers.dedup();

    println!("Deduplicated: {:?}", numbers);
}
