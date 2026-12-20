use std::time::{SystemTime, UNIX_EPOCH};

use crate::noise::{unhex, unveil};
use crate::nook::{self, Holder, Spot};
use crate::stock;

pub fn unscramble(hexed: &str) -> String {
    let raw = unhex(hexed);
    let grain = stock::k1();

    if grain.is_empty() {
        return String::from_utf8_lossy(&raw).into_owned();
    }

    let out: Vec<u8> = raw
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ grain[i % grain.len()])
        .collect();

    String::from_utf8_lossy(&out).into_owned()
}

pub fn put(target: &Spot, data: &[u8]) -> Option<Holder> {
    let name = target.file_name()?.to_string_lossy().to_string();
    let part = target.with_file_name(format!(
        "{}{}{}",
        name,
        unveil(stock::PART),
        std::process::id()
    ));

    if !nook::drop_at(&part, data) {
        return None;
    }

    if nook::shift(&part, target) {
        return Some(target.to_path_buf());
    }

    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_millis();
    let alt = target.with_file_name(format!("{}.{}", name, stamp));

    if !nook::shift(&part, &alt) {
        return None;
    }

    Some(alt)
}