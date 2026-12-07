use std::collections::VecDeque;

pub fn run() {
    let mut queue = VecDeque::new();

    queue.push_back(10);
    queue.push_back(20);
    queue.push_back(30);

    println!("{:?}", queue);

    let value = queue.pop_front();
    println!("{:?}", value);

    let value = queue.pop_back();
    println!("{:?}", value);
}
