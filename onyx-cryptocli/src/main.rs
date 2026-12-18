mod api_engine;

//use api_engine::ApiEngine;
mod ui;
//use std::env;
//use std::error::Error;
//use std::io::{self, Write};

const CRYPTO_API_URL: &str = "https://data-api.binance.vision/api/v3/ticker/price";

fn main(){
    /*let _ = dotenvy::dotenv().ok();

    let url = match env::var("CRYPTO_API_URL") {
        Ok(url) => url,
        Err(env::VarError::NotPresent) => CRYPTO_API_URL.to_owned(),
        Err(error) => return Err(error.into()),
    };

    if url.trim().is_empty() {
        return Err("Zmienna CRYPTO_API_URL jest pusta".into());
    }

    let tickers = ApiEngine::new(url.trim()).fetch_prices()?;
    let mut output = io::BufWriter::new(io::stdout().lock());
    for ticker in tickers {
        writeln!(output, "{}\t{}", ticker.symbol, ticker.price)?;
    }
    output.flush()?;

    Ok(())*/
    ui::clear_screen();
    ui::show_banner();
    ui::show_main_menu();
}
