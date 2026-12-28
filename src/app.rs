use std::fs;

use eframe::egui::{self, TextEdit};

use crate::buffer::GapBuffer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shortcut {
    Open,
    Save,
    SaveAs,
    New,
}

fn shortcut_from_event(event: &egui::Event) -> Option<Shortcut> {
    let egui::Event::Key {
        key,
        pressed,
        repeat,
        modifiers,
        ..
    } = event
    else {
        return None;
    };

    if !*pressed || *repeat || !modifiers.ctrl {
        return None;
    }

    match *key {
        egui::Key::O if !modifiers.shift => Some(Shortcut::Open),
        egui::Key::S if modifiers.shift => Some(Shortcut::SaveAs),
        egui::Key::S => Some(Shortcut::Save),
        egui::Key::M if !modifiers.shift => Some(Shortcut::New),
        egui::Key::Enter if !modifiers.shift => Some(Shortcut::New),
        _ => None,
    }
}

#[derive(Default)]
pub struct EdtextApp {
    buffer: GapBuffer,
    path: String,
    status: String,
}

impl EdtextApp {
    fn open_file(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Text", &["txt", "md"])
            .pick_file()
        else {
            return;
        };

        match fs::read_to_string(&path) {
            Ok(text) => {
                self.buffer = GapBuffer::new(text);
                self.buffer.set_gap_char(0);
                self.path = path.to_string_lossy().into_owned();
                self.status = format!("Otworzono: {}", self.path);
            }
            Err(error) => {
                self.status = format!("Błąd otwierania: {error}");
            }
        }
    }

    fn new_document(&mut self) {
        self.buffer = GapBuffer::new("");
        self.path.clear();
        self.status = "Nowy dokument".to_owned();
    }

    fn write_file(&mut self, path: String) {
        match fs::write(&path, self.buffer.as_str()) {
            Ok(()) => {
                self.path = path;
                self.status = format!("Zapisano: {}", self.path);
            }
            Err(error) => {
                self.status = format!("Błąd zapisu: {error}");
            }
        }
    }

    fn save_file(&mut self) {
        let path = if self.path.is_empty() {
            let Some(path) = rfd::FileDialog::new()
                .add_filter("Text", &["txt", "md"])
                .save_file()
            else {
                return;
            };
            path.to_string_lossy().into_owned()
        } else {
            self.path.clone()
        };
        self.write_file(path);
    }

    fn save_file_as(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Text", &["txt", "md"])
            .save_file()
        else {
            return;
        };
        self.write_file(path.to_string_lossy().into_owned());
    }
}

impl eframe::App for EdtextApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Color32::from_rgba_unmultiplied(12, 12, 12, 255).to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut shortcuts = Vec::new();
        ui.ctx().input_mut(|input| {
            input.events.retain(|event| {
                if let Some(shortcut) = shortcut_from_event(event) {
                    shortcuts.push(shortcut);
                    false
                } else {
                    true
                }
            });
        });

        for shortcut in shortcuts {
            match shortcut {
                Shortcut::Open => self.open_file(),
                Shortcut::Save => self.save_file(),
                Shortcut::SaveAs => self.save_file_as(),
                Shortcut::New => self.new_document(),
            }
        }

        let _ = egui::MenuBar::new().ui(ui, |ui| {
            let _ = ui.menu_button("Plik", |ui| {
                if ui.button("Nowy").clicked() {
                    self.new_document();
                }
                if ui.button("Otwórz (C-o)").clicked() {
                    self.open_file();
                }
                if ui.button("Zapisz (C-s)").clicked() {
                    self.save_file();
                }
                if ui.button("Zapisz jako").clicked() {
                    self.save_file_as();
                }
            });
        });

        ui.horizontal(|ui| {
            ui.label("Plik:");
            ui.add(
                TextEdit::singleline(&mut self.path)
                    .hint_text("ścieżka pliku")
                    .desired_width(360.0),
            );
        });

        ui.label(self.status.as_str());
        ui.add_space(8.0);

        let _ = TextEdit::multiline(&mut self.buffer)
            .desired_width(ui.available_width())
            .desired_rows(24)
            .show(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::{shortcut_from_event, EdtextApp, Shortcut};
    use crate::buffer::GapBuffer;
    use eframe::egui::{Event, Key, Modifiers};

    fn ctrl_key(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
        }
    }

    #[test]
    fn maps_open_and_save_shortcuts() {
        assert_eq!(shortcut_from_event(&ctrl_key(Key::O)), Some(Shortcut::Open));
        assert_eq!(shortcut_from_event(&ctrl_key(Key::S)), Some(Shortcut::Save));
    }

    #[test]
    fn maps_save_as_and_new_shortcuts() {
        let save_as = Event::Key {
            key: Key::S,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers {
                ctrl: true,
                shift: true,
                ..Modifiers::default()
            },
        };
        assert_eq!(shortcut_from_event(&save_as), Some(Shortcut::SaveAs));
        assert_eq!(shortcut_from_event(&ctrl_key(Key::M)), Some(Shortcut::New));
        assert_eq!(
            shortcut_from_event(&ctrl_key(Key::Enter)),
            Some(Shortcut::New)
        );
    }

    #[test]
    fn leaves_clipboard_events_untouched() {
        assert_eq!(shortcut_from_event(&Event::Cut), None);
        assert_eq!(shortcut_from_event(&Event::Copy), None);
        assert_eq!(shortcut_from_event(&Event::Paste("text".to_owned())), None);
    }

    #[test]
    fn ignores_unmodified_and_repeated_keys() {
        let mut event = ctrl_key(Key::S);
        let Event::Key { modifiers, .. } = &mut event else {
            unreachable!();
        };
        modifiers.ctrl = false;
        assert_eq!(shortcut_from_event(&event), None);

        let repeated = Event::Key {
            key: Key::S,
            physical_key: None,
            pressed: true,
            repeat: true,
            modifiers: Modifiers {
                ctrl: true,
                ..Modifiers::default()
            },
        };
        assert_eq!(shortcut_from_event(&repeated), None);
    }

    #[test]
    fn new_document_clears_buffer_and_path() {
        let mut app = EdtextApp {
            buffer: GapBuffer::new("text"),
            path: "test.txt".to_owned(),
            ..Default::default()
        };

        app.new_document();

        assert_eq!(app.buffer.as_str(), "");
        assert!(app.path.is_empty());
    }
}
