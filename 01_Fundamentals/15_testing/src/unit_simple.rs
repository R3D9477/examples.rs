pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub fn run() {
    println!("Hello, world from lib {}!", add(1, 2));
}

#[cfg(test)] // compiles this module only when running tests
mod tests {
    // a module containing tests
    use super::*; // imports everything from the parent module

    #[test] // marks a function as a test
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4); // checks whether two values are equal
    }

    #[test]
    fn test_assertions() {
        assert!(true); // checks a boolean condition
        assert_eq!(10, 10); // checks equality
        assert_ne!(10, 20); // checks inequality
    }

    #[test]
    #[should_panic]
    fn test_panic() {
        panic!("Something went wrong");
    }

    #[test]
    #[should_panic(expected = "division by zero")]
    fn test_panic_with_message() {
        panic!("division by zero");
    }
}
