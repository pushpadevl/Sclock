
// src/main.rs - Application entry point
mod app;
mod ui;
mod data;
mod graphics;
mod persistence;
mod utils;

use gtk::prelude::*;
use gtk::Application;

const APP_ID: &str = "com.example.TimetableClock";

fn main() {
    // Initialize the application
    let app = Application::builder()
        .application_id(APP_ID)
        .build();

    app.connect_activate(|app| {
        // Build and show the main application window
        app::TimetableClockApp::new(app).show();
    });

    app.run();
}
