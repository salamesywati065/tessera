use std::ffi::OsStr;
use std::process::{Command as Call, Stdio};

use crate::nook::Spot;

fn build(program: &str, lead: &[String], tail: &OsStr, dir: Option<&Spot>) -> Call {
    let mut call = Call::new(program);
    for item in lead {
        call.arg(item);
    }
    call.arg(tail);

    call.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    if let Some(dir) = dir {
        call.current_dir(dir);
    }

    call
}

pub fn capture(program: &str, lead: &[String]) -> Option<String> {
    let out = Call::new(program)
        .args(lead)
        .stdin(Stdio::null())
        .output()
        .ok()?;

    if !out.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

pub fn call(program: &str, lead: &[String], tail: &Spot) -> std::io::Result<()> {
    build(program, lead, tail.as_os_str(), tail.parent())
        .status()
        .map(|_| ())
}

pub fn hatch(program: &str, lead: &[String], app: &Spot, dir: Option<&Spot>) -> std::io::Result<u32> {
    let ward = build(program, lead, app.as_os_str(), dir).spawn()?;
    Ok(ward.id())
}