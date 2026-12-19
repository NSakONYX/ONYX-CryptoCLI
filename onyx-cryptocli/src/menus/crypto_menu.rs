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
                ui::clear_scrollback();
                ui::hide_cursor();
                ui::cryptomenu_show_ticker_header();

                let page: usize = 0;
                let page_size: usize = 6;
                let total_tickers = data.len();
                let total_pages = total_tickers.div_ceil(page_size);

                for ticker in data.iter().take(6){
                    ui::cryptomenu_show_ticker_row(
                        &ticker.symbol, 
                        &ticker.last_price,
                        &ticker.price_change_percent,
                        &ticker.high_price,
                        &ticker.low_price,
                        &ticker.quote_volume
                    );
                }
                ui::cryptomenu_show_ticker_footer(
                    if total_pages == 0 {0} else { page + 1 },
                    total_pages,
                    total_tickers
                );
                ui::cryptomenu_show_options();
                
            },
            Err(error) => {
                println!("{}", error);
            },
        }
    }




}