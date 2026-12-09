use gtk::glib;
use gtk::prelude::*;

mod config;
mod gnome;
mod nvibrant;
mod ui;

const APP_ID: &str = "com.slasherliev.vibrance";

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(|app| ui::build(app));
    app.run()
}
