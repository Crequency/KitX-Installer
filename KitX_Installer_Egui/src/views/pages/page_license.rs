use eframe::egui;
use eframe::egui::Ui;

use crate::views::application::AppData;
use crate::views::translations::get_lang;

impl LicensePageDrawer for AppData {
    fn draw_body_license(&mut self, ui: &mut Ui) {
        if self.license_content_fetched {
            ui.vertical_centered(|ui| {
                let license_content = self.license_content.clone().unwrap_or(get_lang("fetching", &self.lang)).to_string();
                let license_content_lines = license_content.split('\n');

                let text_style = egui::TextStyle::Body;
                let row_height = ui.text_style_height(&text_style);
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show_rows(ui, row_height, license_content_lines.clone().count(), |ui, row_range| {
                        for row in row_range {
                            ui.label(self.build_content_text(license_content_lines.clone().nth(row).unwrap()));
                        }
                    });
                ui.end_row();
            });
        } else {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
                ui.label("    ");
                ui.label(self.build_content_text(self.license_content.clone().unwrap().as_str()));
            });

            ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
                ui.label("    ");
                ui.label(self.build_content_text("Visit "));
                ui.hyperlink_to(self.build_content_text("LICENSE"), self.license_url.clone());
                ui.label(self.build_content_text(" to read the full license file."));
            });
        }

        ui.add_space(10.0);

        ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
            let agreement = self.build_content_text(&get_lang("1_agree", &self.lang));

            ui.label("    ");
            if ui.checkbox(&mut self.license_agreed, agreement).changed() {
                println!("^ User {} with the license.", if self.license_agreed { "agreed" } else { "disagreed" });
            }
            ui.end_row();
        });
    }
}

pub trait LicensePageDrawer {
    fn draw_body_license(&mut self, ui: &mut Ui);
}
