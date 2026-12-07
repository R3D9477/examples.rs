use std::thread;

pub fn run() {
    let numbers = vec![1, 2, 3, 4, 5];

    thread::scope(|s| {
        // threads to borrow local variables instead of taking ownership
        // thread::scope() guarantees that all spawned threads finish before the scope exits

        s.spawn(|| {
            println!("Thread 1: {:?}", &numbers[0..2]);
        });

        s.spawn(|| {
            println!("Thread 2: {:?}", &numbers[2..5]);
        });
    });

    println!("Original vector: {:?}", numbers);
}
