use eframe::egui;
use eframe::egui::Ui;

use crate::views::application::AppData;
use crate::views::translations::Languages;

impl SelectLanguagePageDrawer for AppData {
    fn draw_lang_selection(&mut self, ui: &mut Ui) {
        ui.label("");
        ui.heading(self.build_heading_text("    Select language: "));
        ui.label("");

        ui.with_layout(egui::Layout::left_to_right(egui::Align::LEFT), |ui| {
            ui.label(self.build_content_text("     "));

            egui::ComboBox::from_label("").selected_text(self.build_content_text(&format!("{:?}", self.lang))).show_ui(ui, |ui| {
                ui.style_mut().wrap = Some(false);
                ui.set_min_width(60.0);
                ui.selectable_value(&mut self.lang, Languages::English, "English");
                ui.selectable_value(&mut self.lang, Languages::Chinese, "简体中文");
            });

            if ui.button(self.build_content_text("OK")).clicked() {
                self.lang_selected = true;

                println!("^ User selected language: {:?}", self.lang);
            }
        });
    }
}

pub trait SelectLanguagePageDrawer {
    fn draw_lang_selection(&mut self, ui: &mut Ui);
}
