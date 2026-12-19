use std::io::{self, IsTerminal, Write};
use std::thread;
use std::time::Duration;
use std::process::Command;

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
    type_print(banner, PURPLE, 2);
    type_print(subtitle, DARK_PURPLE, 40);
    println!();
}

pub fn show_main_menu(){
    println!("{PURPLE}[1]{RESET} Show crypto tickers   {PURPLE}[2]{RESET} Alerts menu   {PURPLE}[3]{RESET} AI raport   {PURPLE}[4]{RESET} Settings   {RED}[5]{RESET} Quit");
    println!("{PURPLE}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n{RESET}");
}

pub fn input_int(prompt: &str, redraw: fn()) -> i32 {
    loop{
        print!("{}", prompt);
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

pub fn cryptomenu_show_ticker_header() {
    println!("\n{:<15} {:>24}", "SYMBOL", "PRICE");
    println!("{PURPLE}{}{RESET}\n", "━".repeat(40));
}

pub fn cryptomenu_show_ticker_row(symbol: &str, price: &str) {
    println!("{:<15} {:>24}", symbol, price);
}