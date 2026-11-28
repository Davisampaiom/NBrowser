#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Settings {
    browser_exe: String,
    extension_dir: String,
    home_url: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            browser_exe: "browser/chrome.exe".into(),
            extension_dir: String::new(),
            home_url: "https://www.google.com".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Bookmark {
    title: String,
    url: String,
}

struct NexusApp {
    settings: Settings,
    address: String,
    bookmarks: Vec<Bookmark>,
    status: String,
    settings_open: bool,
    bookmarks_open: bool,
    tabs: Vec<String>,
    active_tab: usize,
}

impl NexusApp {
    fn root() -> PathBuf {
        std::env::current_exe().ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."))
    }
    fn settings_path() -> PathBuf { Self::root().join("data").join("settings.json") }
    fn bookmarks_path() -> PathBuf { Self::root().join("data").join("bookmarks.json") }

    fn load() -> Self {
        let settings: Settings = fs::read_to_string(Self::settings_path())
            .ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let bookmarks = fs::read_to_string(Self::bookmarks_path())
            .ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        let home = settings.home_url.clone();
        Self {
            settings, address: home.clone(), bookmarks, status: "Pronto".into(),
            settings_open: false, bookmarks_open: false, tabs: vec![home], active_tab: 0,
        }
    }

    fn save_settings(&mut self) {
        let path = Self::settings_path();
        if let Some(parent) = path.parent() { let _ = fs::create_dir_all(parent); }
        match serde_json::to_string_pretty(&self.settings).and_then(|s| {
            fs::write(path, s).map_err(serde_json::Error::io)
        }) {
            Ok(_) => self.status = "Configurações salvas na pasta portátil.".into(),
            Err(e) => self.status = format!("Erro ao salvar: {e}"),
        }
    }

    fn save_bookmarks(&mut self) {
        let path = Self::bookmarks_path();
        if let Some(parent) = path.parent() { let _ = fs::create_dir_all(parent); }
        match serde_json::to_string_pretty(&self.bookmarks).and_then(|s| {
            fs::write(path, s).map_err(serde_json::Error::io)
        }) {
            Ok(_) => self.status = format!("{} favoritos salvos.", self.bookmarks.len()),
            Err(e) => self.status = format!("Erro ao salvar favoritos: {e}"),
        }
    }

    fn browser_path(&self) -> PathBuf {
        let p = PathBuf::from(&self.settings.browser_exe);
        if p.is_absolute() { p } else { Self::root().join(p) }
    }

    fn normalize_url(value: &str) -> String {
        let v = value.trim();
        if v.is_empty() { return "about:blank".into(); }
        if v.starts_with("http://") || v.starts_with("https://") ||
           v.starts_with("file://") || v.starts_with("chrome://") {
            v.to_string()
        } else if v.contains('.') && !v.contains(' ') {
            format!("https://{v}")
        } else {
            format!("https://www.google.com/search?q={}", v.replace(' ', "+"))
        }
    }

    fn open_url(&mut self, raw: &str) {
        let url = Self::normalize_url(raw);
        let exe = self.browser_path();
        if !exe.exists() {
            self.status = format!("Chromium não encontrado: {}. Execute scripts\\download-browser.ps1.", exe.display());
            return;
        }
        let profile = Self::root().join("data").join("profile");
        let mut cmd = Command::new(exe);
        cmd.arg(format!("--user-data-dir={}", profile.display()))
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .arg("--disable-sync")
            .arg("--new-window")
            .arg(format!("--app={url}"));
        let ext = self.settings.extension_dir.trim();
        if !ext.is_empty() && Path::new(ext).exists() {
            cmd.arg(format!("--load-extension={ext}"));
        }
        match cmd.spawn() {
            Ok(_) => {
                self.status = format!("Abrindo {url}");
                if !self.tabs.iter().any(|t| t == &url) { self.tabs.push(url.clone()); }
                self.active_tab = self.tabs.len().saturating_sub(1);
                self.address = url;
            }
            Err(e) => self.status = format!("Não foi possível iniciar Chromium: {e}"),
        }
    }

    fn import_bookmarks(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Favoritos HTML", &["html", "htm"]).pick_file() {
            match fs::read_to_string(&path) {
                Ok(html) => {
                    let re = regex::Regex::new(r#"(?is)<a\b[^>]*href\s*=\s*["']([^"']+)["'][^>]*>(.*?)</a>"#).unwrap();
                    let strip = regex::Regex::new(r"<[^>]+>").unwrap();
                    let mut imported = Vec::new();
                    for cap in re.captures_iter(&html) {
                        let url = cap.get(1).map(|m| m.as_str().trim()).unwrap_or("");
                        let title = cap.get(2).map(|m| strip.replace_all(m.as_str(), "").to_string()).unwrap_or_default();
                        if (url.starts_with("http://") || url.starts_with("https://")) && !title.trim().is_empty() {
                            imported.push(Bookmark { title: title.trim().into(), url: url.into() });
                        }
                    }
                    let count = imported.len();
                    for b in imported {
                        if !self.bookmarks.iter().any(|x| x.url == b.url) { self.bookmarks.push(b); }
                    }
                    self.save_bookmarks();
                    self.status = format!("{count} favoritos lidos do arquivo.");
                }
                Err(e) => self.status = format!("Erro lendo HTML: {e}"),
            }
        }
    }
}

impl eframe::App for NexusApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("◈ NEXUS");
                ui.label(egui::RichText::new("BROWSER").small().color(egui::Color32::from_rgb(110, 170, 220)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("⚙").on_hover_text("Configurações").clicked() { self.settings_open = true; }
                    if ui.button("★").on_hover_text("Favoritos").clicked() { self.bookmarks_open = !self.bookmarks_open; }
                });
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("＋ Nova aba").clicked() {
                    let home = self.settings.home_url.clone();
                    self.tabs.push(home.clone());
                    self.active_tab = self.tabs.len() - 1;
                    self.address = home.clone();
                    self.open_url(&home);
                }
                ui.add_space(8.0);
                for i in 0..self.tabs.len() {
                    let label = format!("{} {}", if i == self.active_tab { "●" } else { "○" }, i + 1);
                    if ui.selectable_label(i == self.active_tab, label).clicked() {
                        self.active_tab = i;
                        self.address = self.tabs[i].clone();
                    }
                }
                if self.tabs.len() > 1 && ui.small_button("×").on_hover_text("Fechar aba selecionada").clicked() {
                    self.tabs.remove(self.active_tab);
                    self.active_tab = self.active_tab.min(self.tabs.len().saturating_sub(1));
                    if let Some(url) = self.tabs.get(self.active_tab) { self.address = url.clone(); }
                }
            });
            ui.horizontal(|ui| {
                if ui.button("←").on_hover_text("Voltar (na janela Chromium)").clicked() {
                    self.status = "Use Alt+Seta esquerda na janela Chromium para voltar.".into();
                }
                if ui.button("↻").on_hover_text("Recarregar (na janela Chromium)").clicked() {
                    self.status = "Use Ctrl+R na janela Chromium para recarregar.".into();
                }
                let response = ui.add_sized([ui.available_width() - 76.0, 30.0],
                    egui::TextEdit::singleline(&mut self.address).hint_text("Pesquisar ou digitar endereço"));
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let url = self.address.clone();
                    if let Some(t) = self.tabs.get_mut(self.active_tab) { *t = Self::normalize_url(&url); }
                    self.open_url(&url);
                }
                if ui.button("Ir ↗").clicked() {
                    let url = self.address.clone();
                    if let Some(t) = self.tabs.get_mut(self.active_tab) { *t = Self::normalize_url(&url); }
                    self.open_url(&url);
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(48.0);
                ui.label(egui::RichText::new("NEXUS").size(42.0).strong());
                ui.label(egui::RichText::new("Seu espaço na web.").size(16.0).color(egui::Color32::GRAY));
                ui.add_space(24.0);
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 420.0).max(0.0) / 2.0);
                    let r = ui.add_sized([420.0, 38.0], egui::TextEdit::singleline(&mut self.address).hint_text("O que você quer acessar?"));
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        let u = self.address.clone(); self.open_url(&u);
                    }
                });
                ui.add_space(20.0);
                if ui.button("Abrir página").clicked() { let u = self.address.clone(); self.open_url(&u); }
                ui.add_space(26.0);
                ui.label(egui::RichText::new("ATALHOS").small().color(egui::Color32::GRAY));
                ui.horizontal_wrapped(|ui| {
                    for (name, url) in [("Google", "https://www.google.com"), ("YouTube", "https://www.youtube.com"), ("Brave Search", "https://search.brave.com"), ("GitHub", "https://github.com")] {
                        if ui.button(name).clicked() { self.address = url.into(); self.open_url(url); }
                    }
                });
                ui.add_space(24.0);
                ui.label(egui::RichText::new(&self.status).small().color(egui::Color32::GRAY));
            });
        });

        if self.settings_open {
            let mut open = self.settings_open;
            let mut save = false;
            let mut open_pw = false;
            egui::Window::new("Configurações do Nexus").open(&mut open).show(ctx, |ui| {
                ui.label("Executável Chromium (relativo à pasta do Nexus ou caminho completo)");
                ui.text_edit_singleline(&mut self.settings.browser_exe);
                ui.label("Pasta de extensão descompactada (opcional)");
                ui.text_edit_singleline(&mut self.settings.extension_dir);
                ui.label("Página inicial");
                ui.text_edit_singleline(&mut self.settings.home_url);
                if ui.button("Salvar configurações").clicked() { save = true; }
                ui.separator();
                ui.label("Dados do perfil ficam em data/profile.");
                if ui.button("Abrir gerenciador de senhas do Chromium").clicked() { open_pw = true; }
            });
            self.settings_open = open;
            if save { self.save_settings(); }
            if open_pw { self.open_url("chrome://password-manager/settings"); }
        }

        if self.bookmarks_open {
            let mut open = self.bookmarks_open;
            let mut import = false;
            let mut chosen: Option<String> = None;
            egui::Window::new("Favoritos").open(&mut open).show(ctx, |ui| {
                if ui.button("Importar favoritos HTML do Brave/Edge").clicked() { import = true; }
                ui.separator();
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    for b in &self.bookmarks {
                        if ui.selectable_label(false, format!("★ {}  —  {}", b.title, b.url)).clicked() {
                            chosen = Some(b.url.clone());
                        }
                    }
                });
            });
            self.bookmarks_open = open;
            if import { self.import_bookmarks(); }
            if let Some(url) = chosen { self.address = url.clone(); self.open_url(&url); }
        }
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 620.0])
            .with_min_inner_size([700.0, 480.0])
            .with_title("Nexus Browser"),
        ..Default::default()
    };
    eframe::run_native("Nexus Browser", options, Box::new(|_cc| Ok(Box::new(NexusApp::load()))))
}
