use {
    super::translations::Languages,
    crate::{
        data::{data_fetcher, data_validator, download_config::DownloadConfig, install_config::InstallConfig},
        utils::arguments_processor,
        views::layout::LayoutDrawer,
        views::pages::{page_select_language::SelectLanguagePageDrawer, page_uninstallation::UninstallationPageDrawer},
    },
    eframe::egui::{self, RichText},
    std::thread::JoinHandle,
};

pub struct AppData {
    pub(crate) init: bool,
    pub(crate) frame_index: i32,
    pub(crate) frame_per_second: i32,
    pub(crate) sudo_mode: bool,
    pub(crate) lang: Languages,
    pub(crate) lang_selected: bool,
    pub(crate) is_uninstall: bool,
    pub(crate) is_uninstall_confirmed: bool,
    pub(crate) uninstall_thread_handle: Option<JoinHandle<()>>,
    pub(crate) steps: i32,
    pub(crate) max_steps_count: i32,
    pub(crate) heading_text_font_size: f32,
    pub(crate) catalog_item_font_size: f32,
    pub(crate) basic_button_font_size: f32,
    pub(crate) tip_text_font_size: f32,
    pub(crate) content_text_font_size: f32,
    pub(crate) license_agreed: bool,
    pub(crate) license_url: String,
    pub(crate) license_url_tried: bool,
    pub(crate) license_url_backup: String,
    pub(crate) license_url_backup_tried: bool,
    pub(crate) license_content: Option<String>,
    pub(crate) license_content_fetched: bool,
    pub(crate) can_goto_install_config_step: bool,
    pub(crate) can_goto_install_step: bool,
    pub(crate) install_config: InstallConfig,
    pub(crate) install_details_visibility: bool,
    pub(crate) install_thread_handle: Option<JoinHandle<()>>,
    pub(crate) download_config: DownloadConfig,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            init: false,
            frame_index: 0,
            frame_per_second: 60,
            sudo_mode: true, // ToDo: Detect whether it's in sudo mode or not
            lang: Languages::English,
            lang_selected: false,
            is_uninstall: arguments_processor::is_to_uninstall(),
            is_uninstall_confirmed: false,
            uninstall_thread_handle: None,
            steps: 0,
            max_steps_count: 5,
            heading_text_font_size: 28.0,
            catalog_item_font_size: 16.0,
            basic_button_font_size: 16.0,
            tip_text_font_size: 18.0,
            content_text_font_size: 14.0,
            license_agreed: false,
            license_url: "https://raw.githubusercontent.com/Crequency/KitX/main/LICENSE".to_string(),
            license_url_tried: false,
            license_url_backup: "https://ghproxy.com/raw.githubusercontent.com/Crequency/KitX/main/LICENSE".to_string(),
            license_url_backup_tried: false,
            license_content: None,
            license_content_fetched: false,
            can_goto_install_config_step: false,
            can_goto_install_step: false,
            install_config: InstallConfig::default(),
            install_details_visibility: false,
            install_thread_handle: None,
            download_config: DownloadConfig::default(),
        }
    }
}

impl AppData {
    fn init(&mut self) {
        if self.init {
            return;
        }

        if !self.is_uninstall {
            if cfg!(target_os = "windows") {
                self.install_config.windows_config.init();
            }

            if self.license_content == None {
                if self.license_url_tried {
                    if self.license_url_backup_tried {
                        let tip = "# Fetching license content failed, please check your network connection.";

                        println!("{}", tip);

                        self.license_content = Some(tip.to_string());
                        self.license_content_fetched = false;
                    } else {
                        println!("# Fetching license content from {}", self.license_url_backup);

                        self.license_url_backup_tried = true;
                        self.license_content = data_fetcher::fetch_string(self.license_url_backup.to_string(), 3 * 1000);

                        self.license_content_fetched = true;
                    }
                } else {
                    println!("# Fetching license content from {}", self.license_url);

                    self.license_url_tried = true;
                    self.license_content = data_fetcher::fetch_string(self.license_url.to_string(), 3 * 1000);

                    self.license_content_fetched = true;
                }
            }

            self.init = true && self.license_content != None;
        } else {
            self.init = true;
        }

        if self.init {
            println!("# Application init, launching GUI ...");
            println!();
        }
    }

    fn validate(&mut self) {
        self.can_goto_install_config_step = self.license_agreed;

        // TODO: Add path validation for other platforms.
        if data_validator::is_path_legal_in_windows(&self.install_config.installation_path) {
            self.can_goto_install_step = true;
        } else {
            self.can_goto_install_step = false;
        }
    }

    pub(crate) fn build_heading_text(&mut self, text: &str) -> RichText {
        RichText::new(text).size(self.heading_text_font_size)
    }

    pub(crate) fn build_catalog_text(&mut self, text: &str) -> RichText {
        RichText::new(text).size(self.catalog_item_font_size)
    }

    pub(crate) fn build_content_text(&mut self, text: &str) -> RichText {
        RichText::new(text).size(self.content_text_font_size)
    }

    pub(crate) fn build_button_text(&mut self, text: &str) -> RichText {
        RichText::new(text).size(self.basic_button_font_size)
    }
}

impl eframe::App for AppData {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.init();

        self.frame_index = self.frame_index + 1;
        if self.frame_index >= self.frame_per_second {
            self.frame_index = 0;
        }

        if self.init {
            egui::CentralPanel::default().show(ctx, |ui| {
                if !self.is_uninstall {
                    if self.lang_selected {
                        self.draw_steps(ui, frame);
                        self.draw_bottom_panel(ui, ctx);
                        self.draw_body(ui);

                        self.validate();
                    } else {
                        self.draw_lang_selection(ui);
                    }
                } else {
                    if self.draw_uninstall(ui, ctx).is_err() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    };
                }
            });
        }
    }
}
