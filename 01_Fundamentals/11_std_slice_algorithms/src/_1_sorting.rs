/*
    sort()	Stable ascending sort
    sort_unstable()	Unstable ascending sort
    sort_by()	Custom comparator
    sort_unstable_by()	Custom unstable comparator
    sort_by_key()	Sort using a key
    reverse()	Reverse element order
*/

#[derive(Debug)]
struct Person {
    name: String,
    age: u32,
}

fn sort_numbers(numbers: &mut [i32]) {
    // Rust slice algorithms generally operate on borrowed data (&[T] or &mut [T])
    // they don't need to know whether the underlying data comes from an array, a Vec<T>, or another contiguous allocation
    numbers.sort();
}

pub fn run() {
    let mut array = [5, 3, 1];
    let mut vector = vec![9, 7, 8];

    sort_numbers(&mut array);
    sort_numbers(&mut vector);

    println!("Sorted array: {:?}", array);
    println!("Sorted vector: {:?}", vector);

    //---------------------------------------------------------------

    let mut numbers = [5, 2, 8, 1, 9, 3];

    numbers.sort(); // Sort ascending

    println!("Sorted (asc): {:?}", numbers);

    numbers.sort_by(|a, b| b.cmp(a)); // Sort descending

    println!("Sored (desc): {:?}", numbers);

    numbers.reverse();

    println!("Reversed: {:?}", numbers);

    let mut people = [
        Person {
            name: "John".into(),
            age: 30,
        },
        Person {
            name: "Alice".into(),
            age: 20,
        },
        Person {
            name: "Bob".into(),
            age: 25,
        },
    ];

    people.sort_by_key(|p| p.age);

    for p in &people {
        println!("{:?}", p);
    }
}
