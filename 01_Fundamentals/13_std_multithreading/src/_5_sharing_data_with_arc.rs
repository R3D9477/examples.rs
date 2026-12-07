use std::sync::Arc;
use std::thread;

// Arc<T> provides shared ownership, not mutable access

pub fn run() {
    let data = Arc::new(vec![10, 20, 30]); // 1. Arc::new() creates shared ownership

    let mut handles = vec![];

    for i in 0..3 {
        let data = Arc::clone(&data); // 2. Arc::clone() increments the atomic reference counter

        let handle = thread::spawn(move || {
            println!("Thread {}: {:?}", i, data);
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap(); // 3. all threads share the same underlying allocation.
    }

    // 4. the allocation is destroyed when the last Arc is dropped
}
