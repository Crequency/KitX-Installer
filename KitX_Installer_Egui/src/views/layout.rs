use std::path::Path;
use std::process::Command;
use std::sync::mpsc;

use eframe::egui;
use eframe::egui::{Color32, Ui};

use crate::platforms::windows::win_installer;
use crate::views::application::AppData;
use crate::views::pages::{
    page_finish::FinishedPageDrawer, page_installation::InstallationPageDrawer, page_installation_config::InstallationConfigPageDrawer, page_introduce::IntroPageDrawer,
    page_license::LicensePageDrawer,
};
use crate::views::translations::get_lang;

impl LayoutDrawer for AppData {
    fn draw_steps(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        egui::SidePanel::left("left_panel")
            .resizable(false)
            .default_width(200.0)
            // .width_range(80.0..=200.0)
            .show_inside(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading(self.build_heading_text(&get_lang("steps", &self.lang)));
                    ui.label("");
                    ui.separator();
                    ui.label("");
                });
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let text_color = if frame.info().system_theme.unwrap_or(eframe::Theme::Dark) == eframe::Theme::Light {
                        Color32::DARK_GREEN
                    } else {
                        Color32::LIGHT_GREEN
                    };
                    let mut catalog_painter = |me: &mut AppData, step: i32, tip: String| {
                        let text_tip = me.build_catalog_text(&tip);
                        if me.steps > step {
                            ui.label(text_tip.color(text_color));
                        } else if me.steps == step {
                            ui.label(text_tip.color(text_color));
                        } else {
                            ui.label(text_tip);
                        }
                        ui.end_row();
                        ui.label("");
                    };
                    catalog_painter(self, 0, get_lang("0_hello", &self.lang));
                    catalog_painter(self, 1, get_lang("1_license", &self.lang));
                    catalog_painter(self, 2, get_lang("2_install_config", &self.lang));
                    catalog_painter(self, 3, get_lang("3_install", &self.lang));
                    catalog_painter(self, 4, get_lang("4_finish", &self.lang));
                });
            });
    }
    fn draw_bottom_panel(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("bottom_panel")
            .resizable(false)
            .min_height(40.0)
            .default_height(40.0)
            .show_inside(ui, |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let previous = self.build_button_text(&get_lang("previous", &self.lang));
                    let next = self.build_button_text(&get_lang("next", &self.lang));
                    let install = self.build_button_text(&get_lang("install", &self.lang));
                    let cancel = self.build_button_text(&get_lang("cancel", &self.lang));
                    let finish = self.build_button_text(&get_lang("finish", &self.lang));

                    if self.steps < 2 {
                        // In [Hello], [License] pages

                        if self.steps == 0 || self.can_goto_install_config_step {
                            if ui.button(next).clicked() {
                                if self.steps == 0 {
                                    println!("^ User clicked [Next] button in [Hello] page.");
                                } else {
                                    println!("^ User clicked [Next] button in [License] page.");
                                }

                                if self.steps < self.max_steps_count - 1 {
                                    self.steps = self.steps + 1;
                                }
                            }
                        }

                        if self.steps != 0 {
                            if ui.button(previous).clicked() {
                                if self.steps == 1 {
                                    println!("^ User clicked [Previous] button in [License] page.");
                                }

                                if self.steps > 0 {
                                    self.steps = self.steps - 1;
                                }
                            }
                        }
                    } else if self.steps == 2 {
                        // In [Install Config] page

                        if self.can_goto_install_step {
                            if ui.button(install).clicked() {
                                println!("^ User clicked [Install] button in [Install Config] page.");

                                self.steps = self.steps + 1;

                                if cfg!(target_os = "windows") {
                                    // Progress Report Channel
                                    let (prcs, prcr) = mpsc::channel();

                                    // Details Report Channel
                                    let (drcs, drcr) = mpsc::channel();

                                    // Cancel Command Send Channel
                                    let (ccscs, ccscr) = mpsc::channel();

                                    self.install_config.progress_channel_receiver = Some(prcr);
                                    self.install_config.install_details_channel_receiver = Some(drcr);
                                    self.install_config.cancel_channel_sender = Some(ccscs);

                                    self.install_thread_handle = Some(win_installer::install(self.lang.clone(), &self.install_config, &self.download_config, prcs, drcs, ccscr));
                                }
                            }
                        }
                        if ui.button(previous).clicked() {
                            println!("^ User clicked [Previous] button in [Install Config] page.");

                            if self.steps > 0 {
                                self.steps = self.steps - 1;
                            }
                        }
                    } else if self.steps == 3 {
                        // In [Install] page

                        // If installation not finished and not canceled, check thread status
                        if self.install_thread_handle.is_some() && self.install_thread_handle.as_ref().unwrap().is_finished() {
                            // Because installation thread finished, we can reset cancel status
                            self.install_config.installation_canceled = false;
                            self.install_config.installation_cancel_requested = false;

                            if self.install_config.install_progress == 1.0 {
                                // If installation finished and succeeded, show the next button
                                if ui.button(next).clicked() {
                                    println!();
                                    println!("^ User clicked [Next] button in [Install] page.");

                                    self.steps = self.steps + 1;
                                }
                            } else {
                                // Force installation progress sync to installation thread.
                                for _ in 0..100 {
                                    self.install_config.update_progress();
                                }

                                // If installation progress not reset to 0.0 but thread finished,
                                //   it means installation thread exit unexpectedly.
                                if self.install_config.install_progress != 0.0 {
                                    if !self.install_config.installation_failed_tip_pushed {
                                        let tip = "! Failed to receive details. This means installation thread exit unexpectedly.";
                                        println!("{}", tip);

                                        self.install_config.install_details.push(tip.to_string());
                                        self.install_config.installation_failed_tip_pushed = true;
                                    }
                                }

                                if ui.button(previous).clicked() {
                                    println!("^ User clicked [Previous] button in [Install] page.");

                                    // Reset thread handle to none.
                                    self.install_thread_handle = None;

                                    self.steps = self.steps - 1;
                                }
                            }
                        } else {
                            // If there is no requested cancellation, we draw the cancel button
                            // Otherwise, we draw the disabled cancel button
                            ui.add_enabled_ui(!self.install_config.installation_cancel_requested, |ui| {
                                if ui.button(cancel).clicked() {
                                    println!();
                                    println!("^ User clicked [Cancel] button in [Install] page.");
                                    println!();

                                    if self.install_config.cancel_channel_sender.is_some() {
                                        // When sending error, it means the receiver has been dropped
                                        // So we can assume the cancellation has been finished
                                        self.install_config.installation_canceled = self.install_config.cancel_channel_sender.as_ref().unwrap().send(1).is_err();

                                        self.install_config.installation_cancel_requested = true;
                                    }
                                }
                            });
                        }
                    } else {
                        // In [Finish] page

                        if ui.button(finish).clicked() {
                            println!("^ User clicked [Finish] button in [Finish] page.");

                            if self.install_config.launch_after_install {
                                if cfg!(target_os = "windows") {
                                    let mut kitx_exe_path = format!(
                                        "{}\\{}",
                                        self.install_config.installation_path.clone(),
                                        if Path::new(format!("{}\\{}", self.install_config.installation_path.clone(), "KitX Dashboard.exe").as_str()).exists() {
                                            "KitX Dashboard.exe"
                                        } else {
                                            "KitX.Dashboard.exe"
                                        }
                                    );
                                    kitx_exe_path = kitx_exe_path.replace("\\\\", "\\");

                                    let _ = Command::new("runas")
                                        .arg("/TrustLevel:0x20000")
                                        .arg(format!("\"{}\"", kitx_exe_path))
                                        .output()
                                        .expect("! Failed to call `cmd` to run `runas.exe` to launch KitX Dashboard.");
                                }
                            }

                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                });
            });
    }
    fn draw_body(&mut self, ui: &mut Ui) {
        ui.vertical_centered(|ui| {
            ui.heading(self.build_heading_text(&get_lang("kitx_installer", &self.lang)));
            ui.label("");

            if self.steps == 0 {
                self.draw_body_hello(ui);
            } else if self.steps == 1 {
                self.draw_body_license(ui);
            } else if self.steps == 2 {
                self.draw_body_installation_config(ui);
            } else if self.steps == 3 {
                self.draw_body_installation(ui);
            } else if self.steps == 4 {
                self.draw_body_finished(ui);
            }
        });
    }
}

pub trait LayoutDrawer {
    fn draw_steps(&mut self, ui: &mut Ui, frame: &mut eframe::Frame);
    fn draw_bottom_panel(&mut self, ui: &mut Ui, ctx: &egui::Context);
    fn draw_body(&mut self, ui: &mut Ui);
}
