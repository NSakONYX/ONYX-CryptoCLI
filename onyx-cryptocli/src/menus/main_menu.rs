use crate::ui;
use crate::menus::crypto_menu::CryptoMenu;

pub struct MainMenu{
    crypto: CryptoMenu,
}

impl MainMenu {
    pub fn new() -> Self {
        Self{
            crypto: CryptoMenu::new(),
        }
    }

    pub fn run(&mut self){
        loop{
            let choice = self.choose_option();

            match choice {
                1 => {
                    self.crypto.run();
                },
                2 => {},
                3 => {},
                4 => {},
                5 => {
                    ui::clear_screen(); 
                    ui::type_print("Closing app...", ui::RED, 50);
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