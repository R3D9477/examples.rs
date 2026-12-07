//-------------------------------------------------------
// simple use of Box<T> to allocate data on the heap

struct User {
    id: u32,
    name: String,
}

struct Config {
    user_id: u32,
    hostname: String,
}

fn get_user_config(user: Box<User>) -> Box<Config> {
    println!("Processing: {}", user.name);
    Box::new(Config {
        user_id: user.id,
        hostname: format!("host-{}-{}", user.id, user.name),
    })
}

pub fn run() {
    let user = Box::new(User {
        id: 1,
        name: String::from("John"),
    });

    let user_config = get_user_config(user);

    //println!("user: {}", user.name); // not available anymore

    println!("id[{}]: {}", user_config.user_id, user_config.hostname);
}
