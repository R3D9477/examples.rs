use std::sync::{Arc, Mutex};
use std::thread;

pub fn run() {
    let counter = Arc::new(Mutex::new(0)); // a Mutex<T> provides mutually exclusive access to shared data

    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);

        let handle = thread::spawn(move || {
            for _ in 0..1000 {
                let mut value = counter.lock().unwrap(); // lock() acquires the mutex, 
                // lock() returns a MutexGuard<T>, which implements Deref and DerefMut

                *value += 1; // modifies the protected value
            }
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Counter: {}", *counter.lock().unwrap());
}
