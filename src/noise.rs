//! Position-keyed XOR veil. Every literal in `stock` sits here as its hex form
//! under this grain, so no plain text shows up in the tree.

pub const VEIL: u8 = 0x6d;

pub fn unhex(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() / 2);
    let raw = text.as_bytes();
    let mut at = 0;
    while at + 1 < raw.len() {
        let hi = (raw[at] as char).to_digit(16);
        let lo = (raw[at + 1] as char).to_digit(16);
        match (hi, lo) {
            (Some(a), Some(b)) => out.push((a * 16 + b) as u8),
            _ => break,
        }
        at += 2;
    }
    out
}

pub fn veil_with(grain: u8, text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for (i, b) in text.bytes().enumerate() {
        out.push_str(&format!("{:02x}", b ^ (grain ^ i as u8)));
    }
    out
}

pub fn unveil_with(grain: u8, hexed: &str) -> String {
    unhex(hexed)
        .iter()
        .enumerate()
        .map(|(i, &b)| (b ^ (grain ^ i as u8)) as char)
        .collect()
}

pub fn veil(text: &str) -> String {
    veil_with(VEIL, text)
}

pub fn unveil(hexed: &str) -> String {
    unveil_with(VEIL, hexed)
}