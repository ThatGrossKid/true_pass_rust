use eframe::egui;
use egui_extras::{Column, TableBuilder};
use crate::sql_influence;
use crate::sql_influence::mysql_aes_decrypt;
use std::env;
use dotenvy::dotenv;

#[derive(Default)]
pub struct MyApp {
    column_names: Vec<String>
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            // Add a heading
            ui.heading("True Pass");
            let available_height = ui.available_height();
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
                .striped(true)
                .resizable(true)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(Column::auto())
                .column(Column::remainder()) // last column fills remaining width
                .min_scrolled_height(0.0)
                .max_scroll_height(available_height) // key part for height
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