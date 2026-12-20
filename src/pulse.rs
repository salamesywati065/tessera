use reqwest::blocking::{Client, Response};
use serde::de::DeserializeOwned;

use crate::noise::unveil;
use crate::stock;

pub struct Pulse {
    client: Client,
    gate: String,
    slot: String,
}

impl Pulse {
    pub fn new() -> Option<Pulse> {
        let client = Client::builder().build().ok()?;
        Some(Pulse {
            client,
            gate: stock::gate(),
            slot: stock::gate_pull(),
        })
    }

    pub fn beat(&self, body: String) -> reqwest::Result<Response> {
        self.client
            .post(&self.gate)
            .headers(stock::cover())
            .body(body)
            .send()
    }

    pub fn pull(&self, body: String) -> reqwest::Result<Response> {
        self.client
            .post(&self.slot)
            .headers(stock::cover())
            .body(body)
            .send()
    }
}

pub fn peek<T: DeserializeOwned>(res: &Response, name: &str) -> Option<T> {
    res.headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| serde_json::from_str(s).ok())
}

pub fn should_stop(res: &Response) -> bool {
    res.headers()
        .get(unveil(stock::R_EXIT))
        .and_then(|v| v.to_str().ok())
        .map(|v| v == stock::one())
        .unwrap_or(false)
}