pub fn run(numbers: &[i32]) {
    //-----------------------------------------------------
    // Basic iteration

    for n in numbers.iter() {
        // creates an iterator over references
        println!("{}", n);
    }

    for n in numbers.into_iter() {
        // values themselves rather than references
        println!("{}", n);
    }

    //-----------------------------------------------------
    // value + index

    let names = ["Alice", "Bob", "Charlie"];

    for (index, name) in names.iter().enumerate() {
        println!("{}: {}", index, name);
    }
}
