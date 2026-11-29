use crate::libs::constants::ALPHANUMERIC_TABLE;
use std::fmt::Write;

pub fn encode_numeric(input: &str) -> String {
    let groups: Vec<u16> = input
        .as_bytes()
        .chunks(3)
        .map(|chunk| {
            chunk
                .iter()
                .fold(0u16, |acc, &b| acc * 10 + u16::from(b - b'0'))
        })
        .collect();
    let mut encoded = String::new();
    for i in groups {
        write!(encoded, "{:b}", i).unwrap();
    }
    encoded
}

pub fn encode_alphanumeric(input: &str) -> String {
    let groups: Vec<&str> = input
        .as_bytes()
        .chunks(2)
        .map(|chunk| std::str::from_utf8(chunk).unwrap())
        .collect();
    let mut encoded = String::new();
    for i in groups {
        let characters: Vec<char> = i.chars().collect();
        let (c1, c2) = match characters[..] {
            [a, b] => (ALPHANUMERIC_TABLE[&a] as u16, ALPHANUMERIC_TABLE[&b] as u16),
            [a] => (ALPHANUMERIC_TABLE[&a] as u16, 0),
            _ => unreachable!("groups contain 1 or 2 characters"),
        };
        if c2 == 0 {
            let pair: u16 = c1;
            write!(encoded, "{:06b}", pair).unwrap();
            continue;
        }
        let pair: u16 = (45 * c1) + c2;
        write!(encoded, "{:011b}", pair).unwrap();
    }
    encoded
}

pub fn encode_byte(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut encoded = String::new();
    for b in bytes {
        write!(encoded, "{:08b}", b).unwrap();
    }
    encoded
}
