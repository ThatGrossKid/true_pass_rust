// Import necessary stuff from the eframe crate
use eframe::egui;
use egui_extras::{Column, TableBuilder};
mod sql_influence;
use crate::sql_influence::mysql_aes_decrypt;
use std::env;
use dotenvy::dotenv;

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

// This struct holds our application's data (state)
// `#[derive(Default)]` makes it easy to create a starting instance
#[derive(Default)]
struct MyApp {
    column_names: Vec<String>
    // We will add more fields here later!
}

// Implement the eframe::App trait for MyApp, telling eframe how to run it
impl eframe::App for MyApp {
    // The `update` method is called every frame to draw the UI
    // `&mut self` allows this method to modify MyApp's fields
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {

        //egui::panel::SidePanel::left("my_left_panel").show(ctx, |ui| {
        //    ui.label("Hello World!");
        //});
        // Show a central panel where we'll put our UI
        egui::CentralPanel::default().show(ctx, |ui| {
            // Add a heading
            ui.heading("True Pass");
            self.column_names.push("Website".to_string());
            self.column_names.push("Username".to_string());
            self.column_names.push("Password".to_string());
            self.column_names.push("Copy".to_string());
            self.column_names.push("Delete".to_string());
            let num_columns = 5;
            let mut table = TableBuilder::new(ui);
            for _ in 0..num_columns {
                table = table.column(Column::auto().resizable(true));
            }
            table
                .column(Column::auto().resizable(true))
                .column(Column::remainder())
                .header(20.0, |mut header| {
                   for i in 0..num_columns {
                    header.col(|ui| {
                        ui.heading(format!("{}", self.column_names[i]));
                    });
                }
                        })
                .body(|mut body| {
                    let entries_result = sql_influence::connect_to_database();
                        if let Ok(entries)= entries_result {
                        for entry in entries{
                            body.row(30.0, |mut row| {
                                dotenv().ok();
                                let secret_key = env::var("SECRET_KEY").unwrap();
                                for i in 0..num_columns {
                                    row.col(|ui| {
                                        if i == 0{
                                            ui.label(format!("{}", entry.website));
                                        }
                                        if i == 1{
                                            ui.label(format!("{}", entry.username));
                                        }
                                        if i == 2{
                                            let plaintext = mysql_aes_decrypt(&entry.password, secret_key.as_bytes());
                                            let password = String::from_utf8(plaintext).unwrap();
                                            ui.label(format!("{}", password));
                                        }
                                    });
                                }
                            }); 
                        }
                    }
                    
                });
        });
        
    }
}
