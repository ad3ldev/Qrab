use crate::libs::{
    corrections::ErrorCorrectionLevels,
    encoding::{encode_alphanumeric, encode_byte, encode_numeric},
    modes::{QRModes, get_mode},
    sizes::determine_smallest_size,
};

mod libs;

fn main() {
    let input = "Hello, World";
    let mode = get_mode(input);
    let (smallest_version, mode_indicator, character_count_indicator, input_size) =
        determine_smallest_size(input, ErrorCorrectionLevels::Quartile);
    println!("Smallest Version: {smallest_version}");
    println!("Mode Indicator: {:04b}", mode_indicator);
    println!(
        "Character Count Indicator: {:0width$b}",
        input_size,
        width = usize::from(character_count_indicator)
    );
    let encoded = match mode {
        QRModes::Numeric => encode_numeric(input),
        QRModes::Alphanumeric => encode_alphanumeric(input),
        QRModes::Byte => encode_byte(input),
    };
    println!("Encoded: {encoded}",);
}
