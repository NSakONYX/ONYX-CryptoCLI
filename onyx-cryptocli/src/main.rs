mod engines;
mod app;
mod menus;
mod ui;

use app::App;



fn main(){
    let app = App::new();

    app.run();
}
