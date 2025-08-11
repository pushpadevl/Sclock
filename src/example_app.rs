
// src/app.rs - Main application logic
use gtk::prelude::*;
use gtk::Application;

use crate::ui::MainWindow;
use crate::data::Timetable;
use crate::persistence::Config;

pub struct TimetableClockApp {
    main_window: MainWindow,
    timetable: Timetable,
    config: Config,
}

impl TimetableClockApp {
    pub fn new(app: &Application) -> Self {
        let config = Config::load_or_default();
        let timetable = Timetable::load_or_default();
        let main_window = MainWindow::new(app, &timetable);

        Self {
            main_window,
            timetable,
            config,
        }
    }

    pub fn show(&self) {
        self.main_window.show();
    }
}
