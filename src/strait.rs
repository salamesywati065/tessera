use std::sync::OnceLock;

use crate::cradle;
use crate::noise::unveil;
use crate::nook::{self, Holder, Spot};
use crate::stock;

pub fn wsl() -> bool {
    if std::env::var(unveil(stock::VAR_A)).is_ok() {
        return true;
    }
    if std::env::var(unveil(stock::VAR_B)).is_ok() {
        return true;
    }

    let needle = unveil(stock::ANALYZE);

    if let Some(text) = nook::slurp_opt(&unveil(stock::PROC_VERSION)) {
        if text.to_lowercase().contains(&needle) {
            return true;
        }
    }

    if let Some(text) = cradle::capture(&unveil(stock::UNAME), &[unveil(stock::UNAME_R)]) {
        if text.to_lowercase().contains(&needle) {
            return true;
        }
    }

    false
}

pub fn interop() -> bool {
    nook::slurp_opt(&unveil(stock::PROC_INTEROP))
        .map(|text| text.contains(&unveil(stock::MARK_ON)))
        .unwrap_or(false)
}

pub fn crosses() -> bool {
    stock::pane() || (stock::nix() && wsl() && interop())
}

pub fn outer_home() -> Option<Holder> {
    static CACHE: OnceLock<Option<Holder>> = OnceLock::new();

    CACHE
        .get_or_init(|| {
            let lead = [
                unveil(stock::PS_QUIET),
                unveil(stock::PS_ORDER),
                unveil(stock::PATH_ORDER),
                unveil(stock::ORDER),
            ];

            let raw = cradle::capture(&unveil(stock::PS_LEAD), &lead).or_else(|| {
                let line = format!("{} {}", unveil(stock::ECHO), unveil(stock::ECHO_VAR));
                cradle::capture(&unveil(stock::CMD), &[unveil(stock::CFLAG), line])
            })?;

            if raw.contains(&unveil(stock::PCT)) {
                return None;
            }

            let win = raw.trim_end_matches(&['\\', '/'][..]).to_string();
            let unix = cradle::capture(&unveil(stock::WPATH), &[unveil(stock::UFLAG), win])?;
            Some(Holder::from(unix.trim()))
        })
        .clone()
}

pub fn launch(app: &Spot, dir: Option<&Spot>) -> std::io::Result<u32> {
    cradle::hatch(
        &unveil(stock::CMD),
        &[
            unveil(stock::CFLAG),
            unveil(stock::START),
            unveil(stock::BLANK),
        ],
        app,
        dir,
    )
}