use std::env;

use crate::noise::unveil;
use crate::nook::{Holder, Spot};
use crate::stock;
use crate::yard::{self, Yard};

pub struct Shed {
    root: Holder,
    outer: Option<Holder>,
    leaves: Vec<Holder>,
}

pub fn base() -> Option<Holder> {
    let shape = stock::shape();

    let mut spot = match shape.base {
        stock::Base::Front => Holder::from(env::var(unveil(stock::SITUATION_FRONT)).ok()?),
        stock::Base::Mac => {
            Holder::from(unveil(stock::SEG_MAC_BASE)).join(env::var(unveil(stock::USER_VAR)).ok()?)
        }
        stock::Base::Nix => Holder::from(env::var(unveil(stock::HOME_VAR)).ok()?),
    };

    for rung in shape.rungs {
        spot.push(unveil(rung));
    }

    Some(spot)
}

impl Shed {
    pub fn plant() -> Option<Shed> {
        let Yard { dir, outer } = yard::prepare()?;
        Some(Shed {
            root: dir,
            outer,
            leaves: Vec::new(),
        })
    }

    pub fn outer(&self) -> Option<&Spot> {
        self.outer.as_deref()
    }

    pub fn push(&mut self, name: &str) -> Holder {
        let leaf = self.root.join(name);
        self.leaves.push(leaf.clone());
        leaf
    }
}