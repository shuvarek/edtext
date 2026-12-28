use std::fs;

use eframe::egui::{self, TextEdit};

use crate::buffer::GapBuffer;

#[derive(Default)]
pub struct EdtextApp {
    buffer: GapBuffer,
    path: String,
    status: String,
}

impl EdtextApp {
    fn open_file(&mut self) {
        match fs::read_to_string(&self.path) {
            Ok(text) => {
                self.buffer = GapBuffer::new(text);
                self.buffer.set_gap_char(0);
                self.status = format!("Otworzono: {}", self.path);
            }
            Err(error) => {
                self.status = format!("Błąd otwierania: {error}");
            }
        }
    }

    fn save_file(&mut self) {
        if self.path.is_empty() {
            self.status = "Najpierw podaj ścieżkę pliku.".to_owned();
            return;
        }

        match fs::write(&self.path, self.buffer.as_str()) {
            Ok(()) => {
                self.status = format!("Zapisano: {}", self.path);
            }
            Err(error) => {
                self.status = format!("Błąd zapisu: {error}");
            }
        }
    }
}

impl eframe::App for EdtextApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Color32::from_rgba_unmultiplied(12, 12, 12, 255).to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.horizontal(|ui| {
            ui.label("Plik:");
            ui.add(
                TextEdit::singleline(&mut self.path)
                    .hint_text("ścieżka pliku")
                    .desired_width(360.0),
            );
            if ui.button("Otwórz").clicked() {
                self.open_file();
            }
            if ui.button("Zapisz").clicked() {
                self.save_file();
            }
        });

        ui.label(self.status.as_str());
        ui.add_space(8.0);

        let _ = TextEdit::multiline(&mut self.buffer)
            .desired_width(ui.available_width())
            .desired_rows(24)
            .show(ui);
    }
}
