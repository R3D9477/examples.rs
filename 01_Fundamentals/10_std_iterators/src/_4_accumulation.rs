pub fn acc_using_fold(numbers: &[i32]) {
    // Calculate sum
    let total: i32 = numbers.iter().fold(0, |acc, x| acc + x);
    // 0 — initial accumulator value.
    // acc — current accumulated value.
    // x — current iterator element.
    //acc + x — operation performed on each iteration.
    println!("Fold (sum): {}", total);

    // Calculate product
    let result = numbers.iter().fold(1, |acc, x| acc * x);
    println!("Fold (product): {}", result); // 24

    // Calculate maximum
    let max = numbers
        .iter()
        .fold(i32::MIN, |acc, x| if *x > acc { *x } else { acc });
    println!("Fold (maximum): {}", max);

    // Build a String
    let result = numbers.iter().fold(String::new(), |mut acc, x| {
        acc.push_str(&x.to_string());
        acc
    });
    println!("Fold (string): {}", result);
}

pub fn acc_using_reduce(numbers: &[i32]) {
    // Calculate sum using reduce
    let sum = numbers.iter().copied().reduce(|acc, x| acc + x);
    println!("Reduce (sum): {:?}", sum); // Some(15)

    // Calculate product using reduce
    let result = numbers.iter().copied().reduce(|acc, x| acc * x);
    println!("Reduce (product): {:?}", result);

    // Calculate maximum using reduce
    let max = numbers
        .iter()
        .copied()
        .reduce(|acc, x| if x > acc { x } else { acc });
    println!("Reduce (maximum): {:?}", max);

    // Calculate minimum using reduce
    let min = numbers
        .iter()
        .copied()
        .reduce(|acc, x| if x < acc { x } else { acc });
    println!("Reduce (minimum): {:?}", min); // Some(10)

    // Concatenate strings
    let words = ["Hello", "Rust", "World"];
    let result = words.iter().map(|s| s.to_string()).reduce(|mut acc, x| {
        acc.push(' ');
        acc.push_str(&x);
        acc
    });
    println!("{:?}", result);
}

pub fn run(numbers: &[i32]) {
    let total: i32 = numbers.iter().sum(); // Calculate a total sum
    println!("Sum: {}", total);

    /*
        fold() vs reduce() (both accumulate iterator elements)
            Feature	            fold()	                        reduce()
            Initial value	    Required	                    Not required
            Empty iterator	    Returns initial value	        Returns None
            Accumulator type	Can differ from element type	Same as element type
            C++ analog          std::accumulate	                std::reduce
    */

    acc_using_fold(numbers);
    acc_using_reduce(numbers);
}
