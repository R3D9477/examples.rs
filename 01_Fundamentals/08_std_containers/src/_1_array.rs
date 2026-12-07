pub fn run() {
    let numbers: [i32; 4] = [10, 20, 30, 40]; // cannot add or remove elements.
    println!("{:?}", numbers);
    println!("{}", numbers[1]);

    let zeros = [0; 10]; // 10 zeros
    println!("{:?}", zeros);
}
