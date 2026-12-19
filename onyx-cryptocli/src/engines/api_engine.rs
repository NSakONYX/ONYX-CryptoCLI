use std::error::Error;
use serde::Deserialize;



#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ticker {
    pub symbol: String,
    pub last_price: String,
    pub price_change: String,
    pub price_change_percent: String,
    pub weighted_avg_price: String,
    pub prev_close_price: String,
    pub last_qty: String,
    pub bid_price: String,
    pub bid_qty: String,
    pub ask_price: String,
    pub ask_qty: String,
    pub open_price: String,
    pub high_price: String,
    pub low_price: String,
    pub volume: String,
    pub quote_volume: String,
    pub open_time: u64,
    pub close_time: u64,
    pub first_id: i64,
    pub last_id: i64,
    pub count: u64,
}

pub fn fetch_prices() -> Result<Vec<Ticker>, Box<dyn Error>> {
    let API_KEY = "https://api.binance.com/api/v3/ticker/24hr";
    let response = ureq::get(API_KEY).call()?;
    let data = response.into_string()?;

    let tickers: Vec<Ticker> = serde_json::from_str(&data)?;

    return Ok(tickers);
}