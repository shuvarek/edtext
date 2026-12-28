pub mod app;
pub mod buffer;

use app::EdtextApp;

pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(format!("edtext {}", env!("CARGO_PKG_VERSION"))),
        ..Default::default()
    };
    eframe::run_native(
        "edtext",
        options,
        Box::new(|_creation_context| Ok(Box::new(EdtextApp::default()))),
    )
}
