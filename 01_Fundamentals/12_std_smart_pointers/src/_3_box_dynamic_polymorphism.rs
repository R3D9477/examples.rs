// box with trait objects (dynamic polymorphism)

trait Animal {
    fn make_sound(&self);
}

struct Dog;

struct Cat;

impl Animal for Dog {
    fn make_sound(&self) {
        println!("Woof!");
    }
}

impl Animal for Cat {
    fn make_sound(&self) {
        println!("Meow!");
    }
}

pub fn run() {
    let animals: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat)]; // Rust provides trait objects using dyn

    for animal in animals {
        animal.make_sound();
    }

    /*
        dyn Animal represents a trait object.
        Box<dyn Animal> owns a heap-allocated object implementing Animal.
        Vec<Box<dyn Animal>> allows storing different concrete types in one collection.
        Method calls use dynamic dispatch.
    */
}
