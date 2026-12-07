use rand::RngExt;
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::Duration;

pub fn run() {
    const THREADS: usize = 4;

    let barrier = Arc::new(Barrier::new(THREADS));

    let mut handles = vec![];

    let mut rng = rand::rng();

    for i in 0..THREADS {
        let barrier = Arc::clone(&barrier);

        let milliseconds = rng.random_range(100..=1000) * i as u64;

        let handle = thread::spawn(move || {
            println!(
                "Barrier (thread {}): starting task A ({}ms)",
                i, milliseconds
            );

            // Simulate some work
            thread::sleep(Duration::from_millis(milliseconds));

            println!("    Barrier (thread {}): finished task A", i);

            // Wait until all threads reach this point
            barrier.wait();

            println!("        Barrier (thread {}): starting task B", i);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}
