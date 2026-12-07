fn do_match(point: &(i32, i32)) {
    match point {
        (0, 0) => println!("The point is at the origin"),
        (0, y) => println!("The point is on the y-axis at (0, {})", y),
        (x, 0) => println!("The point is on the x-axis at ({}, 0)", x),
        (x, y) => println!("The point is at ({}, {})", x, y),
    }
}

fn check_zero_axis(point: &(i32, i32)) {
    match point {
        (0, 0) => println!("X and Y are zero!"),
        (0, _) => println!("X is zero!"),
        (_, 0) => println!("Y is zero!"),
        _ => println!("The point is not on either axis"),
    }
}

pub fn run() {
    let point = (10, 20);
    do_match(&point);
    check_zero_axis(&point);

    let point = (0, 0);
    do_match(&point);
    check_zero_axis(&point);

    let point = (0, 5);
    do_match(&point);
    check_zero_axis(&point);

    let point = (5, 0);
    do_match(&point);
    check_zero_axis(&point);
}
