trait Animal {
    fn name(&self) -> &str;
    fn make_sound(&self) -> &str;
}

struct Dog {
    name: String,
}

impl Animal for Dog {
    fn name(&self) -> &str {
        &self.name
    }

    fn make_sound(&self) -> &str {
        "Woof!"
    }
}

pub fn run() {
    let dog = Dog {
        name: "Rex".to_string(),
    };

    println!("{} says {}", dog.name(), dog.make_sound());
}
