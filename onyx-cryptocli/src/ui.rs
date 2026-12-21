use std::io::{self, IsTerminal, Write};
use std::thread;
use std::time::Duration;
use std::process::Command;
use crate::engines::api_engine::Ticker;
use chrono::{DateTime, Utc};

pub const PURPLE: &str = "\x1b[95m";
pub const DARK_PURPLE: &str = "\x1b[35m";
pub const GREEN: &str = "\x1b[92m";
pub const RED: &str = "\x1b[91m";
pub const YELLOW: &str = "\x1b[93m";
pub const GRAY: &str = "\x1b[90m";
pub const RESET: &str = "\x1b[0m";

pub fn clear_screen() {
    if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/C", "cls"])
            .status()
            .unwrap();
    } else {
        Command::new("clear")
            .status()
            .unwrap();
    }
}

pub fn type_print(text: &str, color: &str, delay_ms: u64) {
    let is_tty = io::stdout().is_terminal();
    let use_color = is_tty && std::env::var_os("NO_COLOR").is_none();
    let delay = Duration::from_millis(if is_tty { delay_ms } else { 0 });

    let mut out = io::stdout().lock();

    if use_color {
        let _ = write!(out, "{color}");
    }

    for ch in text.chars() {
        let _ = write!(out, "{ch}");
        hide_cursor();
        if !delay.is_zero() {
            let _ = out.flush();
            thread::sleep(delay);
        }
    }

    if use_color {
        let _ = write!(out, "{RESET}");
    }
    let _ = writeln!(out);
}

pub fn show_banner() {
    let banner = r#"
 ██████╗ ███╗   ██╗██╗   ██╗██╗  ██╗
██╔═══██╗████╗  ██║╚██╗ ██╔╝╚██╗██╔╝
██║   ██║██╔██╗ ██║ ╚████╔╝  ╚███╔╝ 
██║   ██║██║╚██╗██║  ╚██╔╝   ██╔██╗ 
╚██████╔╝██║ ╚████║   ██║   ██╔╝ ██╗
 ╚═════╝ ╚═╝  ╚═══╝   ╚═╝   ╚═╝  ╚═╝"#;

    let subtitle = "   ━━━  C R Y P T O   C L I  ━━━";

    clear_screen();
    println!("\n\n");
    type_print(banner, PURPLE, 2);
    type_print(subtitle, DARK_PURPLE, 40);
    println!();
}

fn format_timestamp(timestamp: u64) -> String {
    match DateTime::<Utc>::from_timestamp_millis(timestamp as i64) {
        Some(datetime) => {
            datetime.format("%d.%m.%Y %H:%M:%S").to_string()
        },
        None => String::from("Invalid timestamp"),
    }
}

fn change_color(value: f64) -> &'static str {
    if value > 0.0 {
        return GREEN;
    } else if value < 0.0 {
        return RED;
    } else {
        return GRAY;
    }
}

pub fn show_main_menu(){
    println!("\n{PURPLE}[1]{RESET} Show crypto tickers   {PURPLE}[2]{RESET} Alerts menu   {PURPLE}[3]{RESET} AI raport   {PURPLE}[4]{RESET} Settings   {RED}[5]{RESET} Quit");
    println!("{PURPLE}{}{RESET}\n", "─".repeat(85));
}

pub fn input(prompt: &str) -> String {
    print!("\n{GRAY}{}{RESET}", prompt);
    io::stdout().flush().unwrap();

    let mut value = String::new();
    io::stdin().read_line(&mut value).unwrap();

    value.trim().to_string()
}

pub fn input_int(prompt: &str, redraw: fn()) -> i32 {
    loop{
        print!("{GRAY}{}{RESET}", prompt);
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(number) => return number,
            Err(_) => {
                clear_screen();
                redraw();
                println!("{RED}Invalid input, please retry. {RESET}");
            }
        }
    }

}

pub fn wait(seconds: u64) {
    thread::sleep(Duration::from_secs(seconds));
}

pub fn reset_cursor() {
    print!("\x1b[H");
    io::stdout().flush().unwrap();
}

pub fn move_cursor(row: usize, column: usize){
    print!("\x1b[{};{}H", row, column);
    io::stdout().flush().unwrap();
}

pub fn hide_cursor() {
    print!("\x1b[?25l");
    io::stdout().flush().unwrap();
}

pub fn clear_scrollback() {
    print!("\x1b[3J");
    io::stdout().flush().unwrap();
}

pub fn show_cursor() {
    print!("\x1b[?25h");
    io::stdout().flush().unwrap();
}

pub fn cryptomenu_show_ticker_header() {
    println!("\n{:<15} {:>20} {:>20} {:>20} {:>20} {:>20}", "SYMBOL", "PRICE", "24H %", "24H HIGH", "24H LOW", "VOLUME");
    println!("{PURPLE}{}{RESET}", "─".repeat(120));
}

pub fn cryptomenu_show_ticker_footer(page: usize, total_pages: usize, total_tickers: usize){
    println!("{PURPLE}{}PAGE {} / {}  |  TOTAL TICKERS: {}{RESET}\n" , " ".repeat(43), page, total_pages, total_tickers);
    println!{"{} {PURPLE}{}{RESET} {}", " ".repeat(20),"─".repeat(80)," ".repeat(20)}
}

pub fn cryptomenu_show_ticker_row(symbol: &str, price: &str, day_change: &str, day_high: &str, day_low: &str, volume: &str) {
    let change = day_change.parse::<f64>().unwrap_or(0.0);

    let color = if change > 0.0 {
        GREEN
    } else if change < 0.0 {
        RED
    } else {
        GRAY
    };

    println!("{:<15} {GRAY}{:>20}{RESET} {color}{:>20}{RESET} {GRAY}{:>20} {:>20} {:>20}{RESET}", symbol, price, day_change, day_high, day_low, volume);
    println!("{}","─".repeat(120));
}

pub fn cryptomenu_show_options(){
    println!(
        "{PURPLE}{}{:<30}{:<30}{:<30}{RESET}",
        " ".repeat(23), "NAVIGATION", "MARKET TOOLS", "MARKET OVERVIEW"
    );

    println!(
        "{}{:<30}{:<30}{:<30}",
        " ".repeat(23), "[<-] Previous page", "[2] Search ticker", "[6] Top gainers"
    );

    println!(
        "{}{:<30}{:<30}{:<30}",
        " ".repeat(23), "[->] Next page", "[3] Show ticker info", "[7] Top losers"
    );

    println!(
        "{}{:<30}{:<30}{:<30}",
        " ".repeat(23), "[ 1] Go to page", "[4] Sort tickers", "[8] Top volume"
    );

    println!(
        "{}{:<30}{:<30}{RED}{}{GRAY}{}{RESET}",
        " ".repeat(23), "", "[5] Filter tickers", "[esc] ", "Go back"
    );
}

pub fn show_ticker_info(ticker: &Ticker){
    let price_change = ticker.price_change
        .parse::<f64>().unwrap_or(0.0);

    let price_change_percent = ticker.price_change_percent
        .parse::<f64>().unwrap_or(0.0);

    let price_color = change_color(price_change);
    let percent_color = change_color(price_change_percent);

    let formatted_change = format!("{:+.8}", price_change);
    let formatted_percent = format!("{:+.3}", price_change_percent);

    let open_time = format_timestamp(ticker.open_time);
    let close_time = format_timestamp(ticker.close_time);


    println!("\n{PURPLE}{:^125}{RESET}", "MARKET OVERVIEW");
    println!("{}{PURPLE}{}{RESET}", " ".repeat(3),"─".repeat(122));
    println!(
        "{YELLOW}{:^15}{GRAY} {:^20} {:^20} {:^20} {:^25} {:^25}{RESET}",
        "SYMBOL",
        "LAST PRICE",
        "PRICE CHANGE",
        "PRICE CHANGE %",
        "WEIGHTED AVG. PRICE",
        "PREVIOUS CLOSE PRICE"
    );
    println!("{}{GRAY}{}{RESET}", " ".repeat(3),"─".repeat(122));
    println!(
        "{YELLOW}{:^15}{RESET} {:^20} {price_color}{:^20}{RESET} {percent_color}{:^20}{RESET} {:^25} {:^25}",
        ticker.symbol,
        ticker.last_price,
        formatted_change,
        formatted_percent,
        ticker.weighted_avg_price,
        ticker.prev_close_price
    );
    println!("{}{}\n", " ".repeat(3),"─".repeat(122));


    println!("\n{PURPLE}{:^125}{RESET}", "PRICE & ORDER BOOK");
    println!("{}{PURPLE}{}{RESET}", " ".repeat(3),"─".repeat(122));
    println!(
        "{GRAY}{:^20} {:^25} {:^20} {:^35} {:^25}{RESET}",
        "OPEN PRICE",
        "24H HIGH",
        "24H LOW",
        "BEST BID PRICE",
        "BEST ASK PRICE"
    );
    println!("{}{GRAY}{}{RESET}", " ".repeat(3),"─".repeat(122));
    println!(
        "{:^20} {:^25} {:^20} {:^35} {:^25}",
        ticker.open_price,
        ticker.high_price,
        ticker.low_price,
        ticker.bid_price,
        ticker.ask_price
    );
    println!("{}{}\n", " ".repeat(3),"─".repeat(122));


    println!("\n{PURPLE}{:^125}{RESET}", "VOLUME & LIQUIDITY");
    println!("{}{PURPLE}{}{RESET}", " ".repeat(3),"─".repeat(122));
    println!(
        "{GRAY}{:^20} {:^25} {:^20} {:^35} {:^25}{RESET}",
        "BASE ASSET VOL.",
        "QUOTE ASSET VOL.",
        "LAST TRADE QUANTITY",
        "BEST BID QUANTITY",
        "BEST ASK QUANTITY"
    );
    println!("{}{GRAY}{}{RESET}", " ".repeat(3),"─".repeat(122));
    println!(
        "{:^20} {:^25} {:^20} {:^35} {:^25}",
        ticker.volume,
        ticker.quote_volume,
        ticker.last_qty,
        ticker.bid_qty,
        ticker.ask_qty
    );
    println!("{}{}\n", " ".repeat(3),"─".repeat(122));


    println!("\n{PURPLE}{:^125}{RESET}", "TRADING STATISTICS");
    println!("{}{PURPLE}{}{RESET}", " ".repeat(3),"─".repeat(122));
    println!(
        "{GRAY}{:^20} {:^25} {:^20} {:^35} {:^25}{RESET}",
        "TOTAL TRADES",
        "STATISTICS START TIME",
        "STATISTICS END TIME",
        "FIRST TRADE ID",
        "LAST TRADE ID"
    );
    println!("{}{GRAY}{}{RESET}", " ".repeat(3),"─".repeat(122));
    println!(
        "{:^20} {:^25} {:^20} {:^35} {:^25}",
        ticker.count,
        open_time,
        close_time,
        ticker.first_id,
        ticker.last_id
    );
    println!("{}{}\n", " ".repeat(3),"─".repeat(122));
}
