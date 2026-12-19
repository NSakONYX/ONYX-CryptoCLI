use crate::engines::api_engine;
use crate::ui;

pub struct CryptoMenu;

impl CryptoMenu{
    pub fn new() -> Self {Self}

    pub fn run(&self) {
        self.show_page();
    }

    fn show_page(&self){
        ui::clear_screen();
        
        match api_engine::fetch_prices(){
            Ok(data) => {
                ui::cryptomenu_show_ticker_header();
                for ticker in data{
                    ui::cryptomenu_show_ticker_row(&ticker.symbol, &ticker.price);
                }
            },
            Err(error) => {
                println!("{}", error);
            },
        }
        ui::wait(10);
    }
}