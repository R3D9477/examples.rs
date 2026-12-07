pub fn run() {
    let mut values = vec![Some(10), Some(20), Some(30)];

    while let Some(value) = values.pop() {
        // Pattern matching can be used in loops.
        // The loop continues while pop() returns Some(value).
        // When it returns None, the loop terminates.
        println!("{:?}", value);
    }
}
