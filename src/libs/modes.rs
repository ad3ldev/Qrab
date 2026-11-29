use std::{collections::HashMap, sync::LazyLock};

static ALPHANUMERIC_TABLE: LazyLock<HashMap<char, u8>> = LazyLock::new(|| {
    HashMap::from([
        ('0', 0),
        ('1', 1),
        ('2', 2),
        ('3', 3),
        ('4', 4),
        ('5', 5),
        ('6', 6),
        ('7', 7),
        ('8', 8),
        ('9', 9),
        ('A', 10),
        ('B', 11),
        ('C', 12),
        ('D', 13),
        ('E', 14),
        ('F', 15),
        ('G', 16),
        ('H', 17),
        ('I', 18),
        ('J', 19),
        ('K', 20),
        ('L', 21),
        ('M', 22),
        ('N', 23),
        ('O', 24),
        ('P', 25),
        ('Q', 26),
        ('R', 27),
        ('S', 28),
        ('T', 29),
        ('U', 30),
        ('V', 31),
        ('W', 32),
        ('X', 33),
        ('Y', 34),
        ('Z', 35),
        (' ', 36),
        ('$', 37),
        ('%', 38),
        ('*', 39),
        ('+', 40),
        ('-', 41),
        ('.', 42),
        ('/', 43),
        (':', 44),
    ])
});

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
