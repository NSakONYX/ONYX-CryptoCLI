use crate::engines::api_engine;
use crate::engines::api_engine::Ticker;
use crate::ui;
use crossterm::event::{
    poll, read, Event, KeyCode, KeyEventKind, KeyModifiers
};
use crossterm::terminal::{enable_raw_mode, disable_raw_mode};
use std::time::{Duration, Instant};
use strsim::normalized_levenshtein;




pub struct CryptoMenu{
    page: usize,
    page_size: usize,
}

impl CryptoMenu{
    pub fn new() -> Self {
        Self{
            page: 0,
            page_size: 6,
        }
    }

    pub fn run(&mut self) {
        ui::clear_screen();

        let mut data = match api_engine::fetch_prices() {
            Ok(data) => data,
            Err(error) => {
                println!("{}", error);
                return;
            }
        };
        
        let mut last_refresh = Instant::now();
        enable_raw_mode().unwrap();

        self.show_page(&data);

        loop {
            let total_pages = data.len().div_ceil(self.page_size);
            
            if poll(Duration::from_millis(50)).unwrap() {
                if let Event::Key(key) = read().unwrap() {
                    if key.kind == KeyEventKind::Press {
                        match key.code {
                            KeyCode::Left => {
                                self.previous_page();
                                self.show_page(&data);
                            },

                            KeyCode::Right => {
                                self.next_page(total_pages);
                                self.show_page(&data);
                            },

                            KeyCode::Char('1') => {
                                self.option_go_to_page(&data, total_pages);
                                last_refresh = Instant::now();
                            },

                            KeyCode::Char('2') => {
                                self.option_search_ticker(&data);
                                last_refresh = Instant::now();
                            },

                            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                                disable_raw_mode().unwrap();
                                ui::show_cursor();
                                std::process::exit(0);
                            },

                            KeyCode::Esc | KeyCode::Char('0') => break,

                            _ => {},
                        }
                    }
                }
            }

            if last_refresh.elapsed() >= Duration::from_secs(3) {
                match api_engine::fetch_prices() {
                    Ok(new_data) => {
                        data = new_data;

                        let total_pages = data.len().div_ceil(self.page_size);

                        self.page = self.page.min(
                            total_pages.saturating_sub(1)
                        );

                        self.show_page(&data);
                    },

                    Err(_) => {},
                }

                last_refresh = Instant::now();
            }
        }

        disable_raw_mode().unwrap();
        ui::show_cursor();
    }

    fn show_page(&self, data: &[Ticker]){
            ui::reset_cursor();   
            ui::clear_scrollback();
            ui::hide_cursor();
            ui::cryptomenu_show_ticker_header();

            let total_tickers = data.len();
            let total_pages = total_tickers.div_ceil(self.page_size);

            for ticker in data.iter()
                .skip(self.page * self.page_size)
                .take(self.page_size)
            {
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
                if total_pages == 0 {0} else { self.page + 1 },
                total_pages,
                total_tickers
            );
            ui::cryptomenu_show_options();
        }


//----------------NAVIGATION FUNCTIONS-------------------------------------------

    fn next_page(&mut self, total_pages: usize){
        if self.page + 1 < total_pages{
            self.page += 1;
        }
    }

    fn previous_page(&mut self){
        if self.page > 0 {
            self.page -= 1;
        }
    }

    fn go_to_page(&mut self, target_page: usize, total_pages: usize){
        if target_page > 0 && target_page <= total_pages {
            self.page = target_page - 1;
        }
    }

//----------------OPTION FUNCTIONS-------------------------------------------

    fn option_go_to_page(&mut self, data: &[Ticker], total_pages: usize){
        disable_raw_mode().unwrap();
        ui::show_cursor();

        let value = ui::input("Enter page number (auto-refresh paused): ");

        if let Ok(target_page) = value.parse::<usize>() {
            self.go_to_page(target_page, total_pages);
        }

        enable_raw_mode().unwrap();
        ui::hide_cursor();

        ui::clear_screen();
        self.show_page(data);
    }

    fn option_search_ticker(&mut self, data: &[Ticker]){
        disable_raw_mode().unwrap();
        ui::show_cursor();

        let value = ui::input("Enter ticker name (auto-refresh paused): ");
    
        let searched_ticker = self.search_ticker(&value, data);

        ui::clear_screen();
        
        if let Some(ticker) = searched_ticker {
            println!("Symbol: {}", ticker.symbol);
            println!("Price: {}", ticker.last_price);
        } else {
            println!("Ticker not found.");
        }

        ui::input("Press ENTER to return...");
    

        enable_raw_mode().unwrap();
        ui::hide_cursor();

        ui::clear_screen();
        self.show_page(&data);
    }

//----------------MARKET TOOLS FUNCTIONS-------------------------------------------

    fn search_ticker<'data>(
        &self,
        query: &str,
        data: &'data [Ticker]
    ) -> Option<&'data Ticker>{

        let query = query.trim().to_uppercase();

        if query.is_empty(){return None;}

        let mut best_match: Option<&Ticker> = None;
        let mut best_similarity: f64 = 0.0;

        for ticker in data{
            if ticker.symbol == query{return Some(ticker);}

            else{
                let similarity = normalized_levenshtein(&query, &ticker.symbol);

                if similarity>= 0.8 && similarity > best_similarity{best_similarity = similarity; best_match = Some(ticker);}
            }
        }

        return best_match;
    }

}