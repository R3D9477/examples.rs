fn get_value(option: Option<i32>) -> i32 {
    match option {
        Some(value) => value,
        None => 0,
    }
}

pub fn run1() {
    let number = Some(42);
    let result = get_value(number);
    println!("The value is: {}", result);
}

//----------------------------------------------------------------------------------------

fn find_user(id: u32) -> Option<String> {
    if id == 1 {
        Some("Eugene".to_string())
    } else {
        None
    }
}

pub fn run2() {
    match find_user(1) {
        Some(name) => println!("Found: {}", name),
        None => println!("User not found"),
    }

    let user = find_user(1);

    if let Some(name) = user {
        println!("Found: {}", name);
    }
}

//----------------------------------------------------------------------------------------

fn get_first_element(v: &[i32]) -> Option<&i32> {
    // empty vector returns None, otherwise returns Some(&first_element)
    v.first()
}
