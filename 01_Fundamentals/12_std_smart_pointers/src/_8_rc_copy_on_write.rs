use std::rc::Rc;

pub fn run() {
    let mut a = Rc::new(vec![1, 2, 3]);

    let b = Rc::clone(&a); // a and b refer to the same object in memory

    println!("Before:");
    println!("a: {:p}", Rc::as_ptr(&a));
    println!("b: {:p}", Rc::as_ptr(&b));

    Rc::make_mut(&mut a).push(4); // Rc::make_mut() implements copy-on-write (COW) semantics.
    // clones data if necessary, then returns mutable access
    // a and b refer to different objects on memory

    println!("Before:");
    println!("a: {:p}", Rc::as_ptr(&a));
    println!("b: {:p}", Rc::as_ptr(&b));

    println!("a: {:?}", a);
    println!("b: {:?}", b);
}
