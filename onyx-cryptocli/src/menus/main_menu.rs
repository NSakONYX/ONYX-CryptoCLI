use crate::ui;
use crate::engines::api_engine;

pub struct MainMenu;

impl MainMenu {
    pub fn new() -> Self {Self}

    pub fn run(&self){
        loop{
            let choice = self.choose_option();

            match choice {
                1 => {
                    ui::clear_screen();
                    api_engine::fetch_prices();
                    ui::wait(3);
                },
                2 => {},
                3 => {},
                4 => {},
                5 => {
                    ui::clear_screen(); 
                    println!("Closing app...");
                    ui::wait(1);
                    ui::clear_screen();
                    break;},
                _ => {}
            }
        }

    }

    fn choose_option(&self) -> i32 {
        ui::clear_screen();
        ui::show_main_menu();

        let choice = ui::input_int("Select option: ", ui::show_main_menu);

        return choice;
    }

}