mod api_engine;
mod app;
mod engines;
mod menus;
mod ui;

use app::App;



fn main(){
    let app = App::new();

    app.run();
}
