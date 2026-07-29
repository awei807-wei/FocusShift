mod app_icon;
mod ui;
mod window_row;

use gtk::prelude::*;

fn main() {
    let application = gtk::Application::builder()
        .application_id("dev.focusshift.Demo")
        .build();
    application.connect_activate(ui::build);
    application.run();
}
