struct User {
    id: u32,
    name: String,
    active: bool,
}

fn print_user(user: &User) {
    /*
        id: 0 matches a specific field value.
        active: true checks a boolean field.
        name extracts the field.
        .. ignores the remaining fields.
    */
    match user {
        User { id: 0, name, .. } => println!("System user: {name}"),

        User {
            active: true, name, ..
        } => println!("Active user: {name}"),

        User {
            active: false,
            name,
            ..
        } => println!("Inactive user: {name}"),
    }
}

pub fn run() {
    let user1 = User {
        id: 0,
        name: String::from("System"),
        active: true,
    };

    let user2 = User {
        id: 1,
        name: String::from("Alice"),
        active: true,
    };

    let user3 = User {
        id: 2,
        name: String::from("Bob"),
        active: false,
    };

    print_user(&user1);
    print_user(&user2);
    print_user(&user3);
}
