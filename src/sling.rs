use crate::cradle;
use crate::noise::unveil;
use crate::nook::{self, Spot};
use crate::stock;

pub fn seal(spot: &Spot) {
    let _ = nook::mode(spot, stock::mode());
    let _ = cradle::call(&unveil(stock::CHMOD), &[unveil(stock::PLUS_X)], spot);
}

pub fn loose(app: &Spot) -> std::io::Result<u32> {
    if stock::pane() {
        cradle::hatch(
            &unveil(stock::CMD),
            &[
                unveil(stock::CFLAG),
                unveil(stock::START),
                unveil(stock::BLANK),
            ],
            app,
            app.parent(),
        )
    } else {
        cradle::hatch(&unveil(stock::LEAD_NIX), &[], app, app.parent())
    }
}