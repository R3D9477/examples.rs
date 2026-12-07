mod my_crate;

fn main() {
    // my_crate::private_method(); // This will cause a compilation error because private_method is not accessible outside of my_crate module.
    my_crate::public_method();
}
