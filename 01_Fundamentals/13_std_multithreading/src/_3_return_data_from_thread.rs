use std::thread;

pub fn run() {
    let handle = thread::spawn(|| {
        let mut sum = 0;

        for i in 1..=100 {
            sum += i;
        }

        sum
    });

    let result = handle.join().unwrap(); // return type of join() is: Result<T, Box<dyn Any + Send>>, T is the return type of the thread closure.

    println!("Result: {}", result);
}
