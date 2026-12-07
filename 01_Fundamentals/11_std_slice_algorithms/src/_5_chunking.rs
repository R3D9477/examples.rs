pub fn run() {
    let numbers = [1, 2, 3, 4, 5, 6, 7, 8];

    for chunk in numbers.chunks(3) {
        // produces chunks of three or less elements
        println!("Chunks: {:?}", chunk);
    }

    for chunk in numbers.chunks_exact(2) {
        // produces only complete chunks of two elements
        println!("Chunks: {:?}", chunk);
    }
}
