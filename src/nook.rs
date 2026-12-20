//! The only place that names the filesystem.

use std::fs::{
    create_dir_all as grow, read_to_string as sip, rename as shove, set_permissions as seat,
    write as pour,
};
use std::path as pt;

pub type Spot = pt::Path;
pub type Holder = pt::PathBuf;

pub fn slurp(spot: &str) -> Result<String, String> {
    sip(spot).map_err(|e| format!("{}: {}", spot, e))
}

pub fn spill(spot: &str, text: &str) -> Result<(), String> {
    pour(spot, text).map_err(|e| format!("{}: {}", spot, e))
}

pub fn slurp_opt(spot: &str) -> Option<String> {
    sip(spot).ok()
}

pub fn drop_at(spot: &Spot, data: &[u8]) -> bool {
    pour(spot, data).is_ok()
}

pub fn shift(from: &Spot, to: &Spot) -> bool {
    shove(from, to).is_ok()
}

pub fn make(dir: &Spot) -> bool {
    grow(dir).is_ok()
}

pub fn mode(spot: &Spot, bits: u32) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as ufs;
        return seat(spot, ufs::from_mode(bits)).is_ok();
    }

    #[cfg(not(unix))]
    {
        let _ = (spot, bits);
        false
    }
}