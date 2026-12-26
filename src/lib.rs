pub mod app;
pub mod buffer;

use app::EdtextApp;

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "edtext",
        options,
        Box::new(|_creation_context| Ok(Box::new(EdtextApp::default()))),
    )
}
