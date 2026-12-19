use crate::ui;
use crate::menus::main_menu::MainMenu;



pub struct App{
    main_menu: MainMenu,
}


impl App {
    pub fn new() -> Self {
        Self {
            main_menu: MainMenu::new(),
        }
    }

    pub fn run(&mut self){
        self.app_start();
        self.main_menu.run();

    }

    fn app_start(&self){
        ui::show_banner();
        ui::wait(2);
        ui::show_cursor();
    }

    
}