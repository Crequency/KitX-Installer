use eframe::egui;
use eframe::egui::{IconData, Vec2};

// Load icon from include bytes in rgba8 mode.
// Return `IconData`.
pub fn load_icon() -> IconData {
    let (icon_rgba, icon_width, icon_height) = {
        let icon = include_bytes!("../../assets/icons/icon.ico");
        let image = image::load_from_memory(icon).expect("! Failed to load icon to memory").into_rgba8();
        let (width, height) = image.dimensions();
        let rgba = image.into_raw();
        (rgba, width, height)
    };

    IconData {
        rgba: icon_rgba,
        width: icon_width,
        height: icon_height,
    }
}

// Build native options for the application.
pub fn build_native_options(size: Option<Vec2>) -> eframe::NativeOptions {
    let size = size.unwrap_or(egui::vec2(800.0, 500.0));
    let mut min_size = size.clone();
    min_size.x = 780.0;
    min_size.y = 480.0;

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(size)
            .with_min_inner_size(size)
            .with_drag_and_drop(true)
            .with_icon(load_icon())
            .with_maximize_button(false)
            .with_minimize_button(true)
            .with_resizable(true),
        centered: true,
        ..Default::default()
    };

    options
}
