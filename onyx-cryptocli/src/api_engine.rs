use serde::Deserialize;
use std::collections::HashMap;
use std::error::Error;
use std::time::Duration;

#[derive(Debug, Deserialize)]
struct RawTicker {
    symbol: String,
    price: String,
}

#[derive(Debug, Clone)]
pub struct Ticker {
    pub symbol: String,
    pub price: f64,
}

pub struct ApiEngine {
    base_url: String,
    agent: ureq::Agent,
}

impl ApiEngine{
    pub fn new(base_url: impl Into<String>) -> Self{
        let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duretion::from_secs(5))
        .timeout_read(Duration::from_secs(5))
        .build();
        
        Self{
            base_url: base_url.into().trim_end_matches('/').to_string(),
            agent,
        }
    }
}