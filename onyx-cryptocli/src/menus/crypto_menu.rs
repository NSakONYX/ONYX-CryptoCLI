use crate::engines::api_engine;
use crate::ui;

pub struct CryptoMenu;

impl CryptoMenu{
    pub fn new() -> Self {Self}

    pub fn run(&self) {
        ui::clear_screen();
        match api_engine::fetch_prices(){
            Ok(data) => {
                for ticker in data{
                    println!("{}: {}", ticker.symbol, ticker.price);
                }
            },
            Err(error) => {
                println!("{}", error);
            },
        }
        ui::wait(3);
    }
}