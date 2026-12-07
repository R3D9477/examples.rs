struct Car {
    make: String,
    model: String,
    year: i32,
}

impl Car {
    fn print_info(&self) {
        println!(
            "car: {}, model: {}, year: {}",
            self.make, self.model, self.year
        );
    }

    fn is_new(&self) -> bool {
        self.year == 2026
    }
}

pub fn run() {
    let car = Car {
        make: String::from("car1"),
        model: String::from("Tesla Model S"),
        year: 2023,
    };

    car.print_info();
    println!("is new? {}", car.is_new());
}
