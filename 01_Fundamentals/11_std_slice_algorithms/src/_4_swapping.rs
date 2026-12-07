pub fn run() {
    let mut numbers1 = [1, 2, 3, 4, 5];

    numbers1.swap(0, 3);

    println!("Numbers1: {:?}", numbers1);

    let mut numbers2 = [10, 20, 30, 40, 50];

    numbers2.swap_with_slice(&mut numbers1); // length of slice A and slice B must be the same

    println!("Numbers1: {:?}", numbers1);
    println!("Numbers2: {:?}", numbers2);
}
