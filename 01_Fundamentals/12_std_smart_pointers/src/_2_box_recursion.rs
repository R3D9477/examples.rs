//-------------------------------------------------------
// simple recursive list using Box<T> to allocate nodes on the heap

enum List {
    Cons(i32, Box<List>),
    Nil,
}

pub fn run() {
    let list = List::Cons(
        10,
        Box::new(List::Cons(
            20,
            Box::new(List::Cons(30, Box::new(List::Nil))),
        )),
    );

    println!("List created:");

    let print_list = |list: &List| {
        let mut current = list;
        while let List::Cons(value, next) = current {
            println!("  Value: {}", value);
            current = next;
        }
    };

    print_list(&list);
}
