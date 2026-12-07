fn get_user() -> (&'static str, u32, bool) {
    ("John", 36, true)
}

fn print_user(user: (&str, u32, bool)) {
    println!("Name: {}", user.0);
    println!("Age: {}", user.1);
    println!("Active: {}", user.2);
}

fn divide(a: f64, b: f64) -> (f64, f64) {
    let quotient = a / b;
    let remainder = a % b;

    (quotient, remainder)
}

pub fn run() {
    let user = ("John", 36, true);
    println!("{:?}", user);

    print_user(user);

    let name = user.0;
    let age = user.1;
    let is_active = user.2;
    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("Active: {}", is_active);

    let (name, age, is_active) = user;
    println!("{name}, {age}, {is_active}");

    let (name, _, is_active) = user;
    println!("{name} {is_active}");

    let data = (10, 20, 30, 40, 50);
    let (first, .., last) = data;
    println!("{first}, {last}");

    let user = get_user();
    println!("Name: {}", user.0);
    println!("Age: {}", user.1);
    println!("Active: {}", user.2);

    let (quotient, remainder) = divide(10.0, 3.0);
    println!("Quotient: {quotient}");
    println!("Remainder: {remainder}");

    let data = (
        "John",
        36,
        (180, 80), // nested tuple
    );
    println!("Name: {}", data.0);
    println!("Age: {}", data.1);
    println!("Height: {}", data.2.0);
    println!("Weight: {}", data.2.1);
}
