mod api_engine;
mod app;
use app::App;
mod menus;

//use api_engine::ApiEngine;
mod ui;


const CRYPTO_API_URL: &str = "https://data-api.binance.vision/api/v3/ticker/price";

fn main(){
    let app = App::new();

    app.run();
}
