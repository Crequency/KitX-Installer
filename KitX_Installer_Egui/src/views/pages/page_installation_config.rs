use eframe::egui;
use eframe::egui::Ui;
use native_dialog::FileDialog;

use crate::views::application::AppData;
use crate::views::translations::get_lang;

impl InstallationConfigPageDrawer for AppData {
    fn draw_body_installation_config(&mut self, ui: &mut Ui) {
        egui::Grid::new("installation_config_path_grid")
            .num_columns(3)
            // .spacing([40.0, 4.0])
            .striped(false)
            .show(ui, |ui| {
                ui.label("");
                ui.label(self.build_content_text(&get_lang("2_install_path", &self.lang)));
                ui.with_layout(egui::Layout::left_to_right(egui::Align::TOP), |ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.install_config.installation_path).hint_text("C:\\Program Files\\Crequency\\KitX"));
                    if ui.button("...").clicked() {
                        println!("^ User clicked [Browse] button to select installation path.");

                        let path = FileDialog::new().show_open_single_dir().unwrap();
                        if path.is_some() {
                            self.install_config.installation_path = path.unwrap().to_str().unwrap().to_string();
                        }
                    }
                });
                ui.end_row();
                ui.end_row();
            });

        ui.label("");
        ui.label("");

        egui::Grid::new("installation_config_options_grid")
            .num_columns(3)
            // .spacing([40.0, 4.0])
            .striped(false)
            .show(ui, |ui| {
                let desktop_shortcut = self.build_content_text(&get_lang("2_create_desktop_shortcut", &self.lang));
                let start_menu_shortcut = self.build_content_text(&get_lang("2_create_start_menu_shortcut", &self.lang));
                let portable_install = self.build_content_text(&get_lang("2_install_as_portable_mode", &self.lang));
                let launch_after_install = self.build_content_text(&get_lang("2_launch_after_install", &self.lang));

                ui.label("");
                if ui.checkbox(&mut self.install_config.windows_config.create_desktop_shortcut, desktop_shortcut).changed() {
                    println!(
                        "^ User {} to create desktop shortcut.",
                        if self.install_config.windows_config.create_desktop_shortcut { "chose" } else { "canceled" }
                    );
                };
                ui.end_row();

                ui.label("");
                if self.install_config.windows_config.desktop_path.is_none() {
                    ui.label(get_lang("2_fetch_desktop_path_failed", &self.lang));
                } else {
                    ui.label(format!("({})", self.install_config.windows_config.desktop_path.as_ref().unwrap()));
                }
                ui.end_row();
                ui.end_row();

                if cfg!(target_os = "windows") {
                    ui.label("");
                    if ui.checkbox(&mut self.install_config.windows_config.create_start_menu_shortcut, start_menu_shortcut).changed() {
                        println!(
                            "^ User {} to create start menu shortcut.",
                            if self.install_config.windows_config.create_start_menu_shortcut { "chose" } else { "canceled" }
                        );
                    };
                    ui.end_row();

                    ui.label("");
                    if self.install_config.windows_config.start_menu_path.is_none() {
                        ui.label(get_lang("2_fetch_start_menu_path_failed", &self.lang));
                    } else {
                        ui.label(format!("({})", self.install_config.windows_config.start_menu_path.as_ref().unwrap()));
                    }
                    ui.end_row();
                    ui.end_row();
                }

                ui.label("");
                if ui.checkbox(&mut self.install_config.install_as_portable, portable_install).changed() {
                    println!("^ User {} to install as portable mode.", if self.install_config.install_as_portable { "chose" } else { "canceled" });
                };
                ui.end_row();
                ui.end_row();

                ui.label("");
                if ui.checkbox(&mut self.install_config.launch_after_install, launch_after_install).changed() {
                    println!("^ User {} to launch after install.", if self.install_config.launch_after_install { "chose" } else { "canceled" });
                };
                ui.end_row();
                ui.end_row();

                ui.label("");
                ui.label(format!(
                    "Installing version: {}",
                    if self.download_config.version_patched() {
                        self.download_config.version.clone()
                    } else {
                        "latest (cause version not patched yet)".to_string()
                    }
                ));
                ui.end_row();
                ui.end_row();

                ui.label("");
                ui.label(format!(
                    "Installing profile: {}",
                    self.download_config.profile.clone() + if self.download_config.is_profile_auto_detect { " (auto detect)" } else { "" }
                ));
                ui.end_row();
                ui.end_row();
            });
    }
}

pub trait InstallationConfigPageDrawer {
    fn draw_body_installation_config(&mut self, ui: &mut Ui);
}
