#[derive(Debug, PartialEq)]
pub struct User {
    pub id: u32,
    pub name: String,
}

impl User {
    pub fn new(id: u32, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
        }
    }
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn test_user() {
        let user_id: u32 = 1;
        let user_name: String = "Bob".to_string();

        let user = User::new(user_id, &user_name);

        assert_eq!(user.id, user_id);
        assert_eq!(user.name, user_name);
    }
}
