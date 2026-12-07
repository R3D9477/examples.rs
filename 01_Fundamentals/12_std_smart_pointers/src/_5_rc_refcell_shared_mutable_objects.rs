use std::cell::RefCell;
use std::rc::Rc;

struct Counter {
    value: i32,
}

fn increment(counter: &Rc<RefCell<Counter>>) {
    counter.borrow_mut().value += 1;
}

pub fn run() {
    let counter = Rc::new(RefCell::new(Counter { value: 0 }));

    /*
        Rc provides shared ownership.
        RefCell provides interior mutability.
        borrow_mut() provides temporary mutable access.
    */

    let component_a = Rc::clone(&counter);
    let component_b = Rc::clone(&counter);

    increment(&component_a);
    increment(&component_b);

    println!("Counter: {}", counter.borrow().value);
}
