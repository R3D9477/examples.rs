mod _1_basic_iteration;
mod _2_modification;
mod _3_filtering_and_searching;
mod _4_accumulation;

fn main() {
    let mut numbers = [1, 2, 3, 4, 5];

    _1_basic_iteration::run(&numbers);
    _2_modification::run(&mut numbers);
    _3_filtering_and_searching::run(&numbers);
    _4_accumulation::run(&numbers);
}
