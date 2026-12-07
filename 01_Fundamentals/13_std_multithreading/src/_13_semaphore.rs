use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

struct Semaphore {
    permits: Mutex<usize>,
    condvar: Condvar,
}

impl Semaphore {
    fn new(permits: usize) -> Self {
        Self {
            permits: Mutex::new(permits),
            condvar: Condvar::new(),
        }
    }

    // Acquire one permit
    fn acquire(&self) {
        let mut count = self.permits.lock().unwrap();

        while *count == 0 {
            count = self.condvar.wait(count).unwrap();
        }

        *count -= 1;
    }

    // Release one permit
    fn release(&self) {
        let mut count = self.permits.lock().unwrap();

        *count += 1;

        self.condvar.notify_one();
    }
}

pub fn run() {
    let semaphore = Arc::new(Semaphore::new(3));

    let mut handles = Vec::new();

    for id in 0..10 {
        let sem = Arc::clone(&semaphore);

        let handle = thread::spawn(move || {
            sem.acquire();

            println!("Thread {id} acquired permit");

            thread::sleep(Duration::from_secs(2));

            println!("Thread {id} released permit");

            sem.release();
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }
}
