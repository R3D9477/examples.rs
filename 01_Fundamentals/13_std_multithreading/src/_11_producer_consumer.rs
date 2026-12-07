use std::sync::mpsc;
use std::thread;

#[derive(Debug)]
struct Task {
    id: u32,
    name: String,
    priority: u32,
}

pub fn run() {
    let (tx, rx) = mpsc::channel::<Task>();

    // Producer
    let producer = thread::spawn(move || {
        for i in 1..=5 {
            let task = Task {
                id: i,
                name: format!("Task {}", i),
                priority: (i % 3) + 1,
            };

            tx.send(task).unwrap();
        }
    });

    // Consumer
    let consumer = thread::spawn(move || {
        while let Ok(task) = rx.recv() {
            println!(
                "Processing: id={}, name={}, priority={}",
                task.id, task.name, task.priority
            );
        }
    });

    producer.join().unwrap();
    consumer.join().unwrap();
}
