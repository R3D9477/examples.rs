mod custom;
mod custom_conversion;
mod custom_multierror;
mod option;
mod result;

fn main() {
    println!("Running Option examples:");
    option::run1();
    option::run2();

    println!("\nRunning Result examples:");
    result::run();

    println!("\nRunning Custom examples:");
    custom::run();

    println!("\nRunning Custom Conversion examples:");
    custom_conversion::run();

    println!("\nRunning Custom Multierror examples:");
    custom_multierror::run();
}
