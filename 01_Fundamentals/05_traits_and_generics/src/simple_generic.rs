use std::ops::Add;

fn sum1<T: Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

fn sum2<T>(a: T, b: T) -> T
where
    T: Add<Output = T>,
{
    a + b
}

fn pretty_print<T: std::fmt::Debug>(value: &T) {
    println!("Value: {:?}", value);
}

pub fn run() {
    let number = 42;
    let text = "Hello, world!";
    let float_value = 3.14;

    pretty_print(&number);
    pretty_print(&text);
    pretty_print(&float_value);

    let sum_result = sum1(5, 10);
    println!("Sum: {}", sum_result);

    let sum_result = sum2(5, 10);
    println!("Sum: {}", sum_result);
}
