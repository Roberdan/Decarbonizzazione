//! DecarbPlatform Visualization Application Entry Point

use decarb_viz::DecarbApp;

fn main() -> Result<(), eframe::Error> {
    // Configure logging
    env_logger::init();

    // Configure native window options
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0])
            .with_min_inner_size([800.0, 600.0])
            .with_title("DecarbPlatform Visualization"),
        ..Default::default()
    };

    // Run the application
    eframe::run_native(
        "DecarbPlatform",
        options,
        Box::new(|cc| Box::new(DecarbApp::new(cc))),
    )
}
