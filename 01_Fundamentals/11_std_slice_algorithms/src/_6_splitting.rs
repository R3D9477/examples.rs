pub fn run() {
    let numbers = [10, 20, 30, 40, 50];

    let (left, right) = numbers.split_at(2);

    println!("Lieft: {:?}", left);
    println!("Right: {:?}", right);

    let numbers = [1, 2, 0, 3, 4, 0, 5];

    let parts: Vec<&[i32]> = numbers.split(|&x| x == 0).collect(); // split based on a predicate

    println!("Based on predicate (0): {:?}", parts);
}
