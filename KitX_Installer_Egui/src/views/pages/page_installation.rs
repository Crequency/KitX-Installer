use eframe::egui;
use eframe::egui::{RichText, Ui};

use crate::views::application::AppData;
use crate::views::translations::get_lang;

impl InstallationPageDrawer for AppData {
    fn draw_body_installation(&mut self, ui: &mut Ui) {
        self.install_config.update_progress();
        self.install_config.receive_details();

        ui.vertical(|ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
                ui.label("    ");
                ui.label(RichText::new(get_lang("3_installing", &self.lang)).size(self.tip_text_font_size));
                ui.add(
                    egui::ProgressBar::new(self.install_config.install_progress)
                        .animate(false)
                        .show_percentage()
                        .desired_width(ui.available_width() - 30.0),
                );
            });
            ui.end_row();
            ui.add_space(10.0);

            if self.install_details_visibility {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
                    ui.label("    ");
                    if ui.button(self.build_button_text(&get_lang("3_hide_details", &self.lang))).clicked() {
                        self.install_details_visibility = false;
                    }
                });
                ui.end_row();
                ui.add_space(10.0);

                let text_style = egui::TextStyle::Body;
                let row_height = ui.text_style_height(&text_style);
                let lines = self.install_config.install_details.clone();
                egui::ScrollArea::vertical().auto_shrink([false; 2]).show_rows(ui, row_height, lines.len(), |ui, row_range| {
                    for row in row_range {
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
                            let line = &lines[row];
                            ui.label("    ");
                            if ui.label(self.build_content_text(line.clone().as_str())).on_hover_text(line.clone()).hovered() {}
                        });
                        // ui.add_space(5.0);
                    }
                });
            } else {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
                    ui.label("    ");
                    if ui.button(self.build_button_text(&get_lang("3_view_details", &self.lang))).clicked() {
                        self.install_details_visibility = true;
                    }
                });
                ui.end_row();
            }
        });
    }
}

pub trait InstallationPageDrawer {
    fn draw_body_installation(&mut self, ui: &mut Ui);
}
