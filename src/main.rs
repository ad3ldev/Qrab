use crate::libs::{corrections::ErrorCorrectionLevels, sizes::determine_smallest_size};

mod libs;

fn main() {
    determine_smallest_size("HELLO WORLD", ErrorCorrectionLevels::Quartile);
}
