use std::collections::BTreeMap;

pub fn run() {
    // BTreeMap stores values associated with keys in sorted order.
    // C++ equivalent: std::map

    let mut users = BTreeMap::new();

    users.insert(30, "Alice");
    users.insert(10, "Bob");
    users.insert(20, "Charlie");

    println!("{:?}", users);

    for (id, name) in &users {
        println!("{}: {}", id, name);
    }

    if users.contains_key(&10) {
        println!("10 exists");
    }

    if let Some(name) = users.get(&20) {
        println!("20 is {}", name);
    }
}
