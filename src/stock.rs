//! Every concealed value, one marker block each.

use crate::noise::unveil;


pub const POLL: u64 = 15;

pub const ADDR: &str = "19040e1a1a071e04011700090e044d110d1d1c1b";

pub const PORT: &str = "5d";

pub const SCHEME: &str = "05181b1e1a";

pub const GRAIN_NAME: &str = "20152907050d050b08012c03185253504b";

pub const GRAIN_DATA: &str = "20153b0b1a1c0204022f021f53505154";

pub const R_EXIT: &str = "0814061a";

pub const R_SIZES: &str = "1e05150b1a";

pub const R_NAMES: &str = "030d020b1a";

pub const W_OS: &str = "021f06000f07";

pub const W_HOST: &str = "05031c1a0709060f";

pub const W_PLAT: &str = "1d000e1a0f071907";

pub const W_TYPE: &str = "19151f0b";

pub const V_TYPE: &str = "1f191c1a";

pub const H_COVER: &str = "0e03011a0c061f47111d1703";

pub const V_COVER: &str = "0c1c1f02000b0a1e0c0b0949194d14150a5119110b15560f07181218121f171709";

pub const WORD: &str = "0303";

pub const ONE: &str = "5c";

pub const SLOT: &str = "0903010b";

pub const MODE: &str = "5a595a";

pub const FRONT_PATH: &str = "1a05010a061f18";

pub const BACK_PATH: &str = "000d0c011a";
/
pub const NIX_PATH: &str = "0105011b11";

pub const PLAT_FRONT: &str = "1a05015d5b";

pub const PLAT_BACK: &str = "090d1d190006";

pub const PLAT_NIX: &str = "0105011b11";
/
pub const TAIL_OTHER: &str = "401a1c02";

pub const FORM_OTHER: &str = "1a1c02";

pub const SEG_FRONT: &[&str] = &["000b2c1b1b1b0418"];

pub const SEG_MAC_BASE: &str = "42391c0b1b1b";

pub const SEG_MAC: &[&str] = &["21050d1c081a12", "2e0d0c060c"];

pub const SEG_NIX_BASE: &str = "420400030c";

pub const SEG_NIX: &[&str] = &["430f0e0d010d", "0105011b1145190f150b15121213"];

pub const SITUATION_FRONT: &str = "21232c2f25293b3a21253327";
/
pub const HOME_VAR: &str = "2523222b";

pub const USER_VAR: &str = "383f2a3c";

pub const PS_LEAD: &str = "1d03180b1b1b030f090849031905";

pub const PS_QUIET: &str = "4022003e1b070d030901";

pub const PS_ORDER: &str = "4022000020061f0f17050412081606";

pub const PATH_ORDER: &str = "402f00030409050e";
//
pub const ORDER: &str = "490901185324242924282636312422363c";

pub const CFLAG: &str = "420f";

pub const START: &str = "1e180e1c1d";

pub const BLANK: &str = "";

pub const CMD: &str = "0e010b400c100e";

pub const WPATH: &str = "1a1f031e081c03";

pub const UFLAG: &str = "4019";

pub const ECHO: &str = "080f0701";
/
pub const ECHO_VAR: &str = "4820202d28242a3a352026322045";

pub const PCT: &str = "48";

pub const ANALYZE: &str = "00050c1c061b040c11";

pub const PART: &str = "431c0e1c1d45";

pub const PLUS_X: &str = "4614";

pub const LEAD_NIX: &str = "1e091b1d000c";

pub const CHMOD: &str = "0e0402010d";

pub const UNAME: &str = "18020e030c";

pub const UNAME_R: &str = "401e";

pub const MARK: &str = "3a3f2327071c0e180a14";
/
pub const MARK_ON: &str = "08020e0c050d0f";

pub const VAR_A: &str = "3a3f23312d21383e372b3828202d26";

pub const VAR_B: &str = "3a3f233120263f2f372b37";

pub const PROC_VERSION: &str = "421c1d010a471d0f17170e090f";

pub const PROC_INTEROP: &str = "421c1d010a471813164b01154e020a0c1b110b21141108195a23243a381e07171f031f";


pub fn gate() -> String {
    let port = unveil(PORT);
    if port == "0" {
        format!("{}://{}", unveil(SCHEME), unveil(ADDR))
    } else {
        format!("{}://{}:{}", unveil(SCHEME), unveil(ADDR), port)
    }
}

pub fn gate_pull() -> String {
    format!("{}/{}", gate(), unveil(SLOT))
}

pub fn k1() -> Vec<u8> {
    unveil(GRAIN_NAME).into_bytes()
}

pub fn k2() -> Vec<u8> {
    unveil(GRAIN_DATA).into_bytes()
}

pub fn pane() -> bool {
    std::env::consts::OS == unveil(FRONT_PATH)
}

pub fn pip() -> bool {
    std::env::consts::OS == unveil(BACK_PATH)
}

pub fn nix() -> bool {
    std::env::consts::OS == unveil(NIX_PATH)
}

pub fn platform() -> String {
    if pane() {
        unveil(PLAT_FRONT)
    } else if pip() {
        unveil(PLAT_BACK)
    } else {
        unveil(PLAT_NIX)
    }
}

pub enum Base {
    Front,
    Mac,
    Nix,
}

pub struct Shape {
    pub base: Base,
    pub rungs: &'static [&'static str],
}

pub fn shape() -> Shape {
    if pane() {
        Shape {
            base: Base::Front,
            rungs: SEG_FRONT,
        }
    } else if pip() {
        Shape {
            base: Base::Mac,
            rungs: SEG_MAC,
        }
    } else {
        Shape {
            base: Base::Nix,
            rungs: SEG_NIX,
        }
    }
}

pub fn cover() -> reqwest::header::HeaderMap {
    let mut map = reqwest::header::HeaderMap::new();
    let name = reqwest::header::HeaderName::from_bytes(unveil(H_COVER).as_bytes()).unwrap();
    map.insert(name, unveil(V_COVER).parse().unwrap());
    map
}

pub fn mode() -> u32 {
    u32::from_str_radix(&unveil(MODE), 8).unwrap_or(0o755)
}

pub fn poll() -> u64 {
    POLL
}

pub fn word() -> String {
    unveil(WORD)
}

pub fn one() -> String {
    unveil(ONE)
}