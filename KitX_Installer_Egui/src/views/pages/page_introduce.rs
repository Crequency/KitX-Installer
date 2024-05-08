use eframe::egui;
use eframe::egui::Ui;

use crate::views::application::AppData;
use crate::views::translations::get_lang;

impl IntroPageDrawer for AppData {
    fn draw_body_hello(&mut self, ui: &mut Ui) {
        ui.with_layout(egui::Layout::top_down(egui::Align::TOP), |ui| {
            ui.label(self.build_content_text(&get_lang("0_intro", &self.lang)));
            ui.label(self.build_content_text(&get_lang("0_install_on_your_device", &self.lang)));
            ui.label("    ");
            ui.label(self.build_content_text(&get_lang("0_connect_internet", &self.lang)));
            ui.label(self.build_content_text(&get_lang("0_traffic_charges", &self.lang)));
            ui.label("    ");
            ui.horizontal_wrapped(|ui| {
                ui.label(self.build_content_text(&get_lang("0_fetch_src_codes", &self.lang)));
                ui.hyperlink_to(self.build_content_text(&get_lang("github", &self.lang)), "https://github.com/Crequency/KitX");
                ui.label(self.build_content_text("."));
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(self.build_content_text(&get_lang("0_visit_home_page", &self.lang)));
                ui.hyperlink_to(self.build_content_text(&get_lang("home_page", &self.lang)), "https://kitx.apps.catrol.cn");
                ui.label(self.build_content_text(&get_lang("0_for_more", &self.lang)));
            });
        });
    }
}

pub trait IntroPageDrawer {
    fn draw_body_hello(&mut self, ui: &mut Ui);
}
