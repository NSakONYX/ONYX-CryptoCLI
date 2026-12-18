use crate::ui;



pub struct App{
    is_running: bool,
}


impl App {
    pub fn new() -> Self {
        Self {is_running: true}
    }

    pub fn run(&mut self){
        self.app_start();
        self.is_running = false;
    }

    fn app_start(&self){
        ui::show_banner();
    }

    fn main_menu(&self) {
        ui::clear_screen();
        ui::show_main_menu();
    }
}