use crate::noise::unveil;
use crate::nook::{self, Holder};
use crate::shed;
use crate::stock;
use crate::strait;

pub struct Yard {
    pub dir: Holder,
    pub outer: Option<Holder>,
}

pub fn prepare() -> Option<Yard> {
    let dir = shed::base()?;
    if !nook::make(&dir) {
        return None;
    }

    if strait::crosses() {
        let outer = strait::outer_home()?.join(unveil(stock::SEG_FRONT[0]));
        if !nook::make(&outer) {
            return None;
        }
        return Some(Yard {
            dir,
            outer: Some(outer),
        });
    }

    Some(Yard { dir, outer: None })
}