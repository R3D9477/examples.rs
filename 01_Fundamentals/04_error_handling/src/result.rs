fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}

fn calculate1() -> Result<i32, String> {
    match divide(10, 2) {
        Ok(value) => Ok(value * 2),
        Err(error) => Err(error),
    }
}

fn calculate2_operator_q() -> Result<i32, String> {
    let value = divide(10, 2)?;
    Ok(value * 2)
}

pub fn run() {
    match calculate1() {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }

    match calculate2_operator_q() {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }
}
