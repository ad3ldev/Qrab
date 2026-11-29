use std::fmt::Write;

pub fn add_terminator_padding(encoded: &mut String) {
    let length = encoded.len();
    let remainder = length % 8;
    if remainder == 0 {
        write!(encoded, "{:08b}", 0).unwrap();
        return;
    }
    let padding = 8 - remainder;
    write!(encoded, "{:0padding$b}", 0).unwrap();
}

pub fn add_padding_till_size(size: u32, encoded: &mut String) {
    let length = encoded.len();
    let (n1, n2): (u8, u8) = (236, 17);
    let left_size = size - length as u32;
    let rounds = left_size / 8;
    for i in 0..rounds {
        let number = match i {
            n if n % 2 == 0 => n1,
            _ => n2,
        };
        write!(encoded, "{:08b}", number).unwrap();
    }
}
