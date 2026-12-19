use std::error::Error;
use serde::Deserialize;



#[derive(Debug, Deserialize)]
pub struct Ticker {
    pub symbol: String,
    pub price: String,
}

pub fn fetch_prices() -> Result<Vec<Ticker>, Box<dyn Error>> {
    let API_KEY = "https://api.binance.com/api/v3/ticker/price";
    let response = ureq::get(API_KEY).call()?;
    let data = response.into_string()?;

    let tickers: Vec<Ticker> = serde_json::from_str(&data)?;

    return Ok(tickers);
}