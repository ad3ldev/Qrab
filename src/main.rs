use crate::libs::{
    corrections::ErrorCorrectionLevels,
    encoding::{encode_alphanumeric, encode_byte, encode_numeric},
    modes::{QRModes, get_mode},
    padding::{add_padding_till_size, add_terminator_padding},
    sizes::{determine_smallest_size, get_total_bits},
};
use std::fmt::Write;

mod libs;

fn main() {
    let input = "HELLO WORLD";
    let error_correction = ErrorCorrectionLevels::Q;
    let mode = get_mode(input);
    let mut encoded = String::new();
    let (smallest_version, mode_indicator, character_count_indicator, input_size) =
        determine_smallest_size(input, error_correction.clone());
    write!(encoded, "{:04b}", mode_indicator).unwrap();
    write!(
        encoded,
        "{:0width$b}",
        input_size,
        width = usize::from(character_count_indicator)
    )
    .unwrap();
    match mode {
        QRModes::Numeric => encoded += &encode_numeric(input),
        QRModes::Alphanumeric => encoded += &encode_alphanumeric(input),
        QRModes::Byte => encoded += &encode_byte(input),
    };
    let bits_needed = get_total_bits(error_correction, smallest_version);
    add_terminator_padding(&mut encoded);
    add_padding_till_size(bits_needed, &mut encoded);
    println!("Encoded: {encoded}",);
}
