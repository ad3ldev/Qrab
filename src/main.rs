use crate::libs::{modes::get_mode, sizes::get_size};

mod libs;

fn main() {
    println!("Hello, world! {}", get_size(42));
    println!("mode is {:?}", get_mode("A42"));
    println!("mode is {:?}", get_mode("42"));
    println!("mode is {:?}", get_mode("a42"));
}
