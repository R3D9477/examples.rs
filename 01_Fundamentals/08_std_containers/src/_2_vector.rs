pub fn run() {
    let mut numbers: Vec<i32> = Vec::new();

    numbers.push(10);
    numbers.push(20);
    numbers.push(30);

    println!("{:?}", numbers);

    println!("{}", numbers[0]);

    if let Some(value) = numbers.get(0) {
        println!("{}", value);
    }

    // iteration over vector
    for number in &numbers {
        println!("{}", number);
    }

    let numbers = vec![10, 20, 30];
    let mut iter = numbers.iter();
    println!("{}", iter.next().unwrap()); // 10
    println!("{}", iter.next().unwrap()); // 20
    println!("{}", iter.next().unwrap()); // 30
    println!("{:?}", iter.next()); // None
}
