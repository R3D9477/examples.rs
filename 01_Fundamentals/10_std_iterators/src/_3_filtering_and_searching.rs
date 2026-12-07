pub fn run(numbers: &[i32]) {
    //-----------------------------------------------------
    // Filter elements

    let even: Vec<i32> = numbers
        .iter()
        .filter(
            /* Because iter() produces &i32, the closure receives a reference to a reference: */
            |x| **x % 2 == 0,
        )
        .copied() // copied() converts &i32 back into i32.
        .collect();

    println!("{:?}", even);

    let even: Vec<i32> = numbers.iter().copied().filter(|x| x % 2 == 0).collect();

    println!("{:?}", even);

    //-----------------------------------------------------
    // Find an element

    let result = numbers.iter().find(|&&x| x > 25);

    println!("{:?}", result);

    let result = numbers.iter().find(|&&x| x > 25).copied(); // the actual value

    println!("{:?}", result);

    //-----------------------------------------------------
    // Find the index of an element

    let index = numbers.iter().position(|&x| x == 300);

    println!("{:?}", index);
}
