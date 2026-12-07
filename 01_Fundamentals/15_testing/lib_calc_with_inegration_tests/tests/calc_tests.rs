use lib_calc_with_inegration_tests::{add, divide, subtract};

#[test]
fn test_add() {
    assert_eq!(add(10, 5), 15);
}

#[test]
fn test_subtract() {
    assert_eq!(subtract(10, 5), 5);
}

#[test]
fn test_divide() {
    assert_eq!(divide(10, 2), Ok(5));
}

#[test]
fn test_divide_by_zero() {
    assert_eq!(divide(10, 0), Err(String::from("Division by zero")));
}
