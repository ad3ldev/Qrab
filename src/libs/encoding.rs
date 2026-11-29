pub fn encode_numeric(input: &str) {
    let groups: Vec<u16> = input
        .as_bytes()
        .chunks(3)
        .map(|chunk| {
            chunk
                .iter()
                .fold(0u16, |acc, &b| acc * 10 + u16::from(b - b'0'))
        })
        .collect();
    for i in groups {
        println!("{:b}", i);
    }
}
