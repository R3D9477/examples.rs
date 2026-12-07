pub fn run() {
    let numbers = [1, 2, 3, 4, 5, 6, 7, 8];

    let index = numbers.partition_point(|&x| x < 5); // the slice must be partitioned according to that predicate.

    println!("Partiion index: {}", index);

    /*
        This means:
        - Elements before index 4 satisfy x < 5.
        - Elements from index 4 onward do not.
    */
}
