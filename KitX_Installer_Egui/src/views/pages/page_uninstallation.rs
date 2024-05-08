use eframe::egui;
use eframe::egui::Ui;
use native_dialog::{MessageDialog, MessageType};

use crate::platforms::windows::win_uninstaller;
use crate::views::application::AppData;

impl UninstallationPageDrawer for AppData {
    fn draw_uninstall(&mut self, ui: &mut Ui, ctx: &egui::Context) -> Result<(), ()> {
        if !self.is_uninstall_confirmed {
            let yes = MessageDialog::new()
                .set_type(MessageType::Info)
                .set_title("Question")
                .set_text("Do you want to uninstall KitX totally ?")
                .show_confirm()
                .unwrap();

            if yes {
                self.is_uninstall_confirmed = true;
                self.uninstall_thread_handle = Some(win_uninstaller::uninstall());
            } else {
                return Err(());
            }
        }

        if !self.uninstall_thread_handle.as_ref().unwrap().is_finished() {
            ui.vertical_centered(|ui| {
                ui.heading(self.build_heading_text("KitX Uninstaller"));
                ui.label("");
                ui.label(self.build_content_text("Please wait, uninstalling ..."));
            });
        } else {
            ui.vertical_centered(|ui| {
                ui.heading(self.build_heading_text("KitX Uninstaller"));
                ui.label("");
                ui.label(self.build_content_text("Uninstall finished."));
                ui.label("");
                ui.label(self.build_content_text("Thank you for using KitX."));
            });

            egui::TopBottomPanel::bottom("bottom_panel")
                .resizable(false)
                .min_height(40.0)
                .default_height(40.0)
                .show_inside(ui, |ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(self.build_button_text("Finish")).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                });
        }

        Ok(())
    }
}

pub trait UninstallationPageDrawer {
    fn draw_uninstall(&mut self, ui: &mut Ui, ctx: &egui::Context) -> Result<(), ()>;
}
