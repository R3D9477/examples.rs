use std::rc::Rc;

pub fn run() {
    let mut data = Rc::new(100);

    if let Some(value) = Rc::get_mut(&mut data) {
        // returns mutable access only if no other strong or weak references exist
        *value = 200;
    }

    println!("Data: {}", data);

    let another = Rc::clone(&data);

    println!("Another: {}", *another); // explicitly dereference

    println!("{:?}", Rc::get_mut(&mut data));
}
