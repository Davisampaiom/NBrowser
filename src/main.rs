#![windows_subsystem = "windows"]

mod tabs;

use eframe::egui::{self, Color32, Frame, Margin};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tabs::{Tab, TabAction};

const HOME_DEFAULT: &str = "https://www.google.com";
const BAR_BG: Color32 = Color32::from_rgb(32, 33, 36);

// ---------- Config (portátil: config.json ao lado do .exe) ----------

#[derive(Serialize, Deserialize)]
struct Config {
    home: String,
    extensions: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            home: HOME_DEFAULT.into(),
            extensions: vec![],
        }
    }
}

fn config_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("config.json")))
        .unwrap_or_else(|| PathBuf::from("config.json"))
}

fn load_config() -> Config {
    std::fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

// ---------- App ----------

struct App {
    tabs: Vec<Tab>,
    active: usize,
    address: String,
    config: Config,
}

impl App {
    fn new() -> Self {
        let config = load_config();
        let mut app = Self {
            tabs: vec![],
            active: 0,
            address: String::new(),
            config,
        };
        let home = app.config.home.clone();
        app.new_tab(&home); // abre a página inicial direto
        app
    }

    fn save_config(&self) {
        if let Ok(s) = serde_json::to_string_pretty(&self.config) {
            let _ = std::fs::write(config_path(), s);
        }
    }

    /// Args para iniciar o Chrome (use onde você abre o Chrome)
    #[allow(dead_code)]
    fn chrome_args(&self) -> Vec<String> {
        let mut args = vec![];
        if !self.config.extensions.is_empty() {
            args.push(format!(
                "--load-extension={}",
                self.config.extensions.join(",")
            ));
        }
        args
    }

    fn normalize(input: &str) -> String {
        let s = input.trim();
        if s.starts_with("http://") || s.starts_with("https://") {
            s.to_string()
        } else if s.contains('.') && !s.contains(' ') {
            format!("https://{s}")
        } else {
            format!("https://www.google.com/search?q={}", s.replace(' ', "+"))
        }
    }

    // ----- abas -----

    fn new_tab(&mut self, url: &str) {
        self.tabs.push(Tab {
            title: "Nova aba".into(),
            url: url.into(),
        });
        self.active = self.tabs.len() - 1;
        self.address = url.into();
        self.engine_new_tab(url);
    }

    fn close_tab(&mut self, i: usize) {
        if self.tabs.len() == 1 {
            // última aba: volta para a página inicial em vez de fechar
            let home = self.config.home.clone();
            self.tabs[0] = Tab {
                title: "Nova aba".into(),
                url: home.clone(),
            };
            self.address = home.clone();
            self.engine_navigate(&home);
            return;
        }
        self.tabs.remove(i);
        self.engine_close_tab(i);
        if self.active >= self.tabs.len() {
            self.active = self.tabs.len() - 1;
        } else if i < self.active {
            self.active -= 1;
        }
        self.select_tab(self.active);
    }

    fn select_tab(&mut self, i: usize) {
        self.active = i;
        self.address = self.tabs[i].url.clone();
        self.engine_select_tab(i);
    }

    fn navigate(&mut self, input: &str) {
        let url = Self::normalize(input);
        self.tabs[self.active].url = url.clone();
        self.address = url.clone();
        self.engine_navigate(&url);
    }

    // ----- TODO: ligue aqui ao seu código do Chrome -----
    fn engine_new_tab(&mut self, _url: &str) {}
    fn engine_close_tab(&mut self, _i: usize) {}
    fn engine_select_tab(&mut self, _i: usize) {}
    fn engine_navigate(&mut self, _url: &str) {}
    fn engine_back(&mut self) {}
    fn engine_forward(&mut self) {}
    fn engine_reload(&mut self) {}
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut tab_action = None;
        let mut go: Option<String> = None;

        egui::TopBottomPanel::top("topbar")
            .frame(
                Frame::NONE
                    .fill(BAR_BG)
                    .inner_margin(Margin::symmetric(8, 6)),
            )
            .show(ctx, |ui| {
                // Linha 1: abas + menu de extensões
                tab_action =
                    tabs::tab_bar(ui, &self.tabs, self.active, &self.config.extensions);

                ui.add_space(6.0);

                // Linha 2: navegação + endereço
                ui.horizontal(|ui| {
                    if ui.button("◀").clicked() {
                        self.engine_back();
                    }
                    if ui.button("▶").clicked() {
                        self.engine_forward();
                    }
                    if ui.button("⟳").clicked() {
                        self.engine_reload();
                    }
                    if ui.button("🏠").clicked() {
                        go = Some(self.config.home.clone());
                    }

                    let resp = ui.add_sized(
                        [ui.available_width(), 26.0],
                        egui::TextEdit::singleline(&mut self.address)
                            .hint_text("Pesquise ou digite um endereço"),
                    );
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        go = Some(self.address.clone());
                    }
                });
            });

        if let Some(a) = tab_action {
            match a {
                TabAction::Select(i) => self.select_tab(i),
                TabAction::New => {
                    let h = self.config.home.clone();
                    self.new_tab(&h);
                }
                TabAction::Close(i) => self.close_tab(i),
                TabAction::OpenUrl(u) => self.new_tab(&u),
                TabAction::AddExtension => {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        self.config
                            .extensions
                            .push(dir.to_string_lossy().to_string());
                        self.save_config();
                    }
                }
                TabAction::RemoveExtension(i) => {
                    self.config.extensions.remove(i);
                    self.save_config();
                }
            }
        }

        if let Some(url) = go {
            self.navigate(&url);
        }

        // Área onde o conteúdo do Chrome aparece
        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ctx, |_ui| {});
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 750.0])
            .with_title("Nexus Browser"),
        ..Default::default()
    };
    eframe::run_native(
        "Nexus Browser",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(App::new()))
        }),
    )
}
