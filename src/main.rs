use snailcall::app;

fn main() -> Result<(), eframe::Error> {
    // Initialize shared resources
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 700.0])
            .with_min_inner_size([500.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "🐌 SnailCall",
        options,
        Box::new(|cc| Ok(Box::new(app::SnailCallApp::new(cc)))),
    )
}
