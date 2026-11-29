use std::{collections::HashMap, sync::LazyLock};

use crate::libs::constants::ALPHANUMERIC_TABLE;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub enum QRModes {
    Numeric,
    Alphanumeric,
    Byte,
}

pub static MODE_INDICATOR: LazyLock<HashMap<QRModes, u8>> = LazyLock::new(|| {
    use QRModes::*;
    HashMap::from([(Numeric, 0b0001), (Alphanumeric, 0b0010), (Byte, 0b0100)])
});

pub fn get_mode(input: &str) -> QRModes {
    let is_digits = !input.is_empty() && input.chars().all(|c| c.is_ascii_digit());
    if is_digits {
        return QRModes::Numeric;
    }
    let is_alphanumeric = input
        .chars()
        .filter(|c| ALPHANUMERIC_TABLE.contains_key(c))
        .count()
        == input.chars().count();
    if is_alphanumeric {
        return QRModes::Alphanumeric;
    }
    QRModes::Byte
}

pub fn get_character_count_indicator(version: u8, mode: QRModes) -> u8 {
    use QRModes::*;
    match version {
        (0..=9) => match mode {
            Numeric => 10,
            Alphanumeric => 9,
            Byte => 8,
        },
        (10..=26) => match mode {
            Numeric => 12,
            Alphanumeric => 11,
            Byte => 16,
        },
        (27..) => match mode {
            Numeric => 14,
            Alphanumeric => 13,
            Byte => 16,
        },
    }
}
