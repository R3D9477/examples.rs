trait UserRepository {
    fn get_username(&self, id: u32) -> Option<String>;
}

struct DatabaseRepository;

impl UserRepository for DatabaseRepository {
    fn get_username(&self, id: u32) -> Option<String> {
        // a real database query here
        Some(format!("User_{}", id))
    }
}

struct UserService<R: UserRepository> {
    repository: R,
}

impl<R: UserRepository> UserService<R> {
    fn new(repository: R) -> Self {
        Self { repository }
    }

    fn get_greeting(&self, id: u32) -> String {
        match self.repository.get_username(id) {
            Some(name) => format!("Hello, {}!", name),
            None => String::from("User not found"),
        }
    }
}

pub fn run() {
    let repository = DatabaseRepository;
    let service = UserService::new(repository);
    let greeting = service.get_greeting(1);
    println!("Greeting message: {}", greeting);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockRepository;

    impl UserRepository for MockRepository {
        fn get_username(&self, id: u32) -> Option<String> {
            match id {
                1 => Some(String::from("Alice")),
                2 => Some(String::from("Bob")),
                _ => None,
            }
        }
    }

    #[test]
    fn test_existing_user() {
        let repository = MockRepository;

        let service = UserService::new(repository);

        assert_eq!(service.get_greeting(1), "Hello, Alice!");
    }

    #[test]
    fn test_missing_user() {
        let repository = MockRepository;

        let service = UserService::new(repository);

        assert_eq!(service.get_greeting(100), "User not found");
    }
}
