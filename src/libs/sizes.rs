use std::{collections::HashMap, sync::LazyLock};

use crate::libs::{
    constants::{CAPACITY_TABLE, MAX_VERSION, MIN_VERSION},
    corrections::ErrorCorrectionLevels,
    modes::QRModes,
    types::DataCapacityMap,
};

static DATA_CAPACITY: DataCapacityMap = LazyLock::new(|| {
    use ErrorCorrectionLevels::*;
    use QRModes::*;

    (1u8..)
        .zip(CAPACITY_TABLE)
        .map(|(version, rows)| {
            let levels = [L, M, Q, H]
                .into_iter()
                .zip(rows)
                .map(|(level, [num, alpha, byte])| {
                    let modes =
                        HashMap::from([(Numeric, num), (Alphanumeric, alpha), (Byte, byte)]);
                    (level, modes)
                })
                .collect();
            (version, levels)
        })
        .collect()
});

pub fn get_size(version: u8) -> u8 {
    let calculate_size = |v: u8| -> u8 { 17 + (v * 4) };
    if version < MIN_VERSION {
        println!("Version {version} is less than the minimum version, defaulting to version 1");
        calculate_size(MIN_VERSION)
    } else if version > MAX_VERSION {
        println!("Version {version} is greater than the maximum version, defaulting to version 40");
        calculate_size(MAX_VERSION)
    } else {
        calculate_size(version)
    }
}
