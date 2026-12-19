mod engines;
mod app;
mod menus;
mod ui;

use app::App;



fn main(){
    let mut app = App::new();

    app.run();
}
