//! Three-round mix. Same arithmetic as the original.

pub fn churn(data: &[u8], grain: &[u8]) -> Vec<u8> {
    if grain.is_empty() {
        return data.to_vec();
    }

    let mut out = data.to_vec();
    let sum: u32 = grain.iter().map(|&b| b as u32).sum();

    for round in (0..=2u32).rev() {
        let shift = ((sum + round * 17) % 256) as u8;

        for i in 0..out.len() {
            out[i] ^= grain[(i * 3 + round as usize) % grain.len()];
            out[i] = out[i]
                .wrapping_sub(grain[(i + round as usize) % grain.len()])
                .wrapping_sub(shift);
        }
    }

    out
}