use crate::libs::{
    constants::{DATA_CAPACITY, ERROR_CORRECTION_TABLE, MAX_VERSION, MIN_VERSION},
    corrections::ErrorCorrectionLevels,
    modes::{MODE_INDICATOR, QRModes, get_character_count_indicator, get_mode},
    types::QRCodeVersion,
};

pub fn determine_smallest_size(
    input: &str,
    error_correction_level: ErrorCorrectionLevels,
) -> (QRCodeVersion, &u8, u8, usize) {
    let mode = get_mode(input);
    let input_size = match mode {
        QRModes::Byte => input.len(),
        _ => input.chars().count(),
    };
    let versions = &DATA_CAPACITY[&error_correction_level][&mode];
    let smallest_version = (MIN_VERSION..=MAX_VERSION)
        .find(|version| {
            versions
                .get(version)
                .is_some_and(|&capacity| usize::from(capacity) >= input_size)
        })
        .unwrap();

    let mode_indicator = &MODE_INDICATOR[&mode];
    let character_count_indicator = get_character_count_indicator(smallest_version, mode);
    (
        smallest_version,
        mode_indicator,
        character_count_indicator,
        input_size,
    )
}

pub fn get_total_bits(
    error_correction_level: ErrorCorrectionLevels,
    version: QRCodeVersion,
) -> u32 {
    let bits = ERROR_CORRECTION_TABLE[&error_correction_level][&version];
    (bits * 8).into()
}
