use std::sync::LazyLock;

use crate::libs::{
    constants::{CAPACITY_TABLE, MAX_VERSION, MIN_VERSION},
    corrections::ErrorCorrectionLevels,
    encoding::encode_numeric,
    modes::{MODE_INDICATOR, QRModes, get_character_count_indicator, get_mode},
    types::DataCapacityMap,
};

static DATA_CAPACITY: DataCapacityMap = LazyLock::new(|| {
    use ErrorCorrectionLevels::*;
    use QRModes::*;

    [Low, Medium, Quartile, High]
        .into_iter()
        .enumerate()
        .map(|(level_idx, level)| {
            let modes = [Numeric, Alphanumeric, Byte]
                .into_iter()
                .enumerate()
                .map(|(mode_idx, mode)| {
                    let versions = (1u8..)
                        .zip(CAPACITY_TABLE.iter())
                        .map(|(version, rows)| (version, rows[level_idx][mode_idx]))
                        .collect();
                    (mode, versions)
                })
                .collect();
            (level, modes)
        })
        .collect()
});

pub fn determine_smallest_size(input: &str, error_correction_level: ErrorCorrectionLevels) {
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
    let character_count_indicator = get_character_count_indicator(smallest_version, mode.clone());
    println!("Version {}", smallest_version);
    println!("Mode Indicator {:04b}", mode_indicator);
    println!(
        "Character Count Indicator {:0width$b}",
        input_size,
        width = usize::from(character_count_indicator)
    );
    match mode {
        QRModes::Numeric => encode_numeric(input),
        _ => println!("Not Implemented Yet"),
    };
}
