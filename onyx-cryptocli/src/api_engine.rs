use serde::Deserialize;
use std::error::Error;
use std::time::Duration;

#[derive(Debug, Deserialize)]
pub struct Ticker {
    pub symbol: String,
    pub price: String,
}

pub struct ApiEngine {
    endpoint: String,
    agent: ureq::Agent,
}

impl ApiEngine {
    pub fn new(endpoint: impl Into<String>) -> Self {
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(5))
            .timeout(Duration::from_secs(10))
            .build();

        Self {
            endpoint: endpoint.into(),
            agent,
        }
    }

    pub fn fetch_prices(&self) -> Result<Vec<Ticker>, Box<dyn Error>> {
        let response = self.agent.get(&self.endpoint).call()?;
        let tickers = serde_json::from_reader(response.into_reader())?;
        Ok(tickers)
    }
}
