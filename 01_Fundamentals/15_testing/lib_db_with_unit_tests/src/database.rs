use crate::user::User;

pub struct Database {
    users: Vec<User>,
}

impl Database {
    pub fn new() -> Self {
        Self { users: Vec::new() }
    }

    pub fn add_user(&mut self, user: User) {
        self.users.push(user);
    }

    pub fn find_user(&self, id: u32) -> Option<&User> {
        self.users.iter().find(|user| user.id == id)
    }
}
