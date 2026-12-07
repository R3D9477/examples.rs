trait Animal {
    fn name(&self) -> &str;
}

trait CanWoof {
    fn woof(&self);
}

struct Dog {
    name: String,
}

impl Animal for Dog {
    fn name(&self) -> &str {
        &self.name
    }
}

impl CanWoof for Dog {
    fn woof(&self) {
        println!("Woof!");
    }
}

fn make_sound<T: Animal + CanWoof>(animal: &T) {
    println!("{} says:", animal.name());
    animal.woof();
}

pub fn run() {
    let dog = Dog {
        name: "Rex".to_string(),
    };

    make_sound(&dog);
}
