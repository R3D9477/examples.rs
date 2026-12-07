mod unit_mock;
mod unit_simple;

use lib_calc_with_inegration_tests;
use lib_db_with_unit_tests;

/*
    Feature	                    Unit tests	            Integration tests
    Location	                Inside src/	            Inside tests/
    Access private functions	Yes	                    No
    Test scope	                Individual modules      Public API
    Dependencies	            Often mocked	        Often real components
    Execution	                cargo test	            cargo test
*/

fn main() {
    unit_simple::run();
    unit_mock::run();

    // too see inegration tests need to do
    // 1. cd lib_calc_with_inegration_tests
    // 2. cargo test --tests -- --list
    println!("{:?}", lib_calc_with_inegration_tests::add(1, 2));
    println!("{:?}", lib_calc_with_inegration_tests::divide(4, 2));
    println!("{:?}", lib_calc_with_inegration_tests::subtract(5, 1));

    // too see inegration tests need to do
    // 1. cd lib_db_with_unit_tests
    // 2. cargo test --tests -- --list
    lib_db_with_unit_tests::run();
}
