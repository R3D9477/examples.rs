use lib_db_with_unit_tests::database::Database;
use lib_db_with_unit_tests::user::User;

#[test]
fn test_user_creation_and_retrieval() {
    let mut db = Database::new();

    let user = User::new(1, "Alice");

    db.add_user(user);

    let result = db.find_user(1);

    assert_eq!(result, Some(&User::new(1, "Alice")));
}

#[test]
fn test_nonexistent_user() {
    let db = Database::new();

    assert_eq!(db.find_user(100), None);
}
