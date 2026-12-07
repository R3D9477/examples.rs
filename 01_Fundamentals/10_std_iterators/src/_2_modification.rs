pub fn run(numbers: &mut [i32]) {
    //-----------------------------------------------------
    // modify the array elements

    for n in numbers.iter_mut() {
        *n *= 10;
    }

    println!("{:?}", numbers);

    //-----------------------------------------------------
    // Transform elements

    let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();

    println!("{:?}", doubled);
}
