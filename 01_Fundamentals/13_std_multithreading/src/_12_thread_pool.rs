use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct ThreadPool {
    workers: Vec<thread::JoinHandle<()>>,
    sender: Option<mpsc::Sender<Job>>,
}

impl ThreadPool {
    fn new(size: usize) -> Self {
        let (sender, receiver) = mpsc::channel::<Job>();
        /*
           mpsc stands for Multi-Producer, Single-Consumer
           it creates two objects:
           - sender — used to send messages (jobs)
           - receiver — used to receive messages (jobs)
        */

        let receiver = Arc::new(Mutex::new(receiver)); // wrapping the receiver in Arc and Mutex
        // only one thread can lock the receiver at a time
        // Arc allows all four threads to own a reference to the receiver
        // Mutex prevents multiple threads from calling recv() on the receiver simultaneously

        let mut workers = Vec::new();

        for id in 0..size {
            let receiver = Arc::clone(&receiver);

            let worker = thread::spawn(move || {
                loop {
                    let job = receiver.lock().unwrap().recv();

                    match job {
                        Ok(job) => {
                            println!("Worker {} executing job", id);
                            job();
                        }
                        Err(_) => {
                            println!("Worker {} shutting down", id);
                            break;
                        }
                    }
                }
            });

            workers.push(worker);
        }

        Self {
            workers,
            sender: Some(sender),
        }
    }

    fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.sender.as_ref().unwrap().send(Box::new(f)).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        println!("ThreadPool: shutting down...");

        // Disconnect channel, allowing workers to exit after processing jobs.
        drop(self.sender.take());

        // Wait for all workers to finish.
        for worker in self.workers.drain(..) {
            worker.join().unwrap();
        }

        println!("ThreadPool: all workers finished!");
    }
}

pub fn run() {
    let pool = ThreadPool::new(4);

    for i in 0..10 {
        pool.execute(move || {
            println!("Job {} started", i);

            thread::sleep(Duration::from_millis(500));

            println!("Job {} finished", i);
        });
    }

    println!("Main: waiting for thread pool...");

    drop(pool);

    println!("Main: application finished!");
}
