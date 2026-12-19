use crate::engines::api_engine;
use crate::ui;
use std::io::repeat;

pub struct CryptoMenu;

impl CryptoMenu{
    pub fn new() -> Self {Self}

    pub fn run(&self) {
        ui::clear_screen();
        loop{
            self.show_page();
            ui::wait(1);
        }
    }

    fn show_page(&self){
        
        
        match api_engine::fetch_prices(){
            Ok(data) => {
                ui::reset_cursor();   
                ui::hide_cursor();
                ui::cryptomenu_show_ticker_header();

                for ticker in data.iter().take(5){
                    ui::cryptomenu_show_ticker_row(
                        &ticker.symbol, 
                        &ticker.last_price,
                        &ticker.price_change_percent,
                        &ticker.high_price,
                        &ticker.low_price,
                        &ticker.quote_volume
                    );
                }
                
            },
            Err(error) => {
                println!("{}", error);
            },
        }
    }




}