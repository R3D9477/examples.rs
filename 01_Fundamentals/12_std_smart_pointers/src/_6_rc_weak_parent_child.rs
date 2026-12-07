use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    name: String,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn test_parent_child() {
    let root = Rc::new(Node {
        name: "Root".into(),
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    let child = Rc::new(Node {
        name: "Child".into(),
        parent: RefCell::new(Rc::downgrade(&root)),
        children: RefCell::new(vec![]),
    });

    root.children.borrow_mut().push(Rc::clone(&child));

    if let Some(parent) = child.parent.borrow().upgrade() {
        println!("Parent: {}", parent.name);
    }

    println!("Root references: {}", Rc::strong_count(&root));
}

fn test_weak() {
    let data = Rc::new(String::from("Hello"));

    let weak = Rc::downgrade(&data); // Rc::downgrade() creates a weak reference (Weak<T>) to a value managed by Rc<T>.

    if let Some(value) = weak.upgrade() {
        println!("Value of Weak: {}", value);
    } else {
        println!("Value of Weak has been dropped");
    }

    println!("Strong: {}", Rc::strong_count(&data)); // 1
    println!("Weak: {}", Rc::weak_count(&data)); // 1
}

pub fn run() {
    test_weak();
    test_parent_child();
}
