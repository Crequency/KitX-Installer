use eframe::egui::Ui;

use crate::views::application::AppData;
use crate::views::translations::get_lang;

impl FinishedPageDrawer for AppData {
    fn draw_body_finished(&mut self, ui: &mut Ui) {
        ui.vertical(|ui| {
            ui.label(self.build_content_text("    "));
            ui.label(self.build_content_text(&get_lang("4_installed", &self.lang)));
            if self.install_config.launch_after_install {
                ui.label(self.build_content_text(&get_lang("4_auto_launch", &self.lang)));
            } else {
                ui.label(self.build_content_text(&get_lang("4_manually_launch", &self.lang)));
            }
            ui.label(self.build_content_text("    "));
        });
    }
}

pub trait FinishedPageDrawer {
    fn draw_body_finished(&mut self, ui: &mut Ui);
}
