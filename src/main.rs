// Import necessary stuff from the eframe crate
mod sql_influence;
pub mod app;
use crate::app::MyApp;

// Main entry point of the program
fn main() -> Result<(), eframe::Error> {
    // Default window settings
    let options = eframe::NativeOptions::default();
    // Start the egui application!
    eframe::run_native(
        "True Pass", // Window title
        options,     // Window settings
        // This creates our app state. Don't worry too much about Box::new for now.
        Box::new(|_cc| Ok(Box::new(MyApp::default()))),
    )
}


