use std::collections::LinkedList;

pub fn run() {
    // LinkedList is a doubly-linked list.
    // C++ equivalent: std::list

    // A Vec is often faster because its elements are contiguous in memory and therefore cache-friendly.

    let mut list = LinkedList::new();

    list.push_back(10);
    list.push_back(20);
    list.push_front(5);

    for value in &list {
        println!("{}", value);
    }

    if let Some(first) = list.front() {
        println!("First element: {}", first);
    }

    if let Some(last) = list.back() {
        println!("Last element: {}", last);
    }
}
