use std::collections::HashMap;

pub fn run() {
    // HashMap stores values associated with keys.
    // C++ equivalent: std::unordered_map

    let mut users = HashMap::new();

    users.insert("Alice", 25);
    users.insert("Bob", 30);
    users.insert("Charlie", 35);

    println!("{:?}", users);

    if users.contains_key("Bob") {
        println!("Bob exists");
    }

    if let Some(age) = users.get("Bob") {
        println!("Bob is {}", age);
    }

    users.insert("Bob", 33);
}
