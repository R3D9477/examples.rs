use std::thread;

pub fn run() {
    let mut handles = vec![];

    for i in 0..5 {
        let handle = thread::spawn(move || {
            println!("Thread {} started", i);

            i * i
        });

        handles.push(handle);
    }

    for handle in handles {
        let result = handle.join().unwrap();
        println!("Result: {}", result);
    }
}
