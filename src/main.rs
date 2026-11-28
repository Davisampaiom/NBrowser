#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
use wry::{
    dpi::{LogicalPosition, LogicalSize, Position, Size},
    Rect, WebContext, WebView, WebViewBuilder,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    home_url: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self { home_url: "https://www.google.com".into() }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Bookmark {
    title: String,
    url: String,
}

struct Tab {
    webview: Option<WebView>,
    url: String,
    title: Arc<Mutex<String>>,
}

impl Tab {
    fn empty() -> Self {
        Self { webview: None, url: String::new(), title: Arc::new(Mutex::new(String::new())) }
    }
    fn display_title(&self) -> String {
        let t = self.title.lock().map(|t| t.clone()).unwrap_or_default();
        let t = if !t.trim().is_empty() {
            t
        } else if !self.url.is_empty() {
            self.url.clone()
        } else {
            "Nova aba".to_string()
        };
        if t.chars().count() > 18 {
            format!("{}…", t.chars().take(18).collect::<String>())
        } else {
            t
        }
    }
}

struct NexusApp {
    settings: Settings,
    address: String,
    bookmarks: Vec<Bookmark>,
    status: String,
    settings_open: bool,
    bookmarks_open: bool,
    tabs: Vec<Tab>,
    active_tab: usize,
    web_context: WebContext,
    pending_tabs: Arc<Mutex<Vec<String>>>,
    content_rect: egui::Rect,
    started: bool,
}

impl NexusApp {
    fn root() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from("."))
    }
    fn settings_path() -> PathBuf { Self::root().join("data").join("settings.json") }
    fn bookmarks_path() -> PathBuf { Self::root().join("data").join("bookmarks.json") }
    fn profile_path() -> PathBuf { Self::root().join("data").join("profile") }

    fn load() -> Self {
        let settings: Settings = fs::read_to_string(Self::settings_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let bookmarks: Vec<Bookmark> = fs::read_to_string(Self::bookmarks_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let profile = Self::profile_path();
        let _ = fs::create_dir_all(&profile);
        Self {
            settings,
            address: String::new(),
            bookmarks,
            status: "Pronto".into(),
            settings_open: false,
            bookmarks_open: false,
            tabs: vec![Tab::empty()],
            active_tab: 0,
            web_context: WebContext::new(Some(profile)),
            pending_tabs: Arc::new(Mutex::new(Vec::new())),
            content_rect: egui::Rect::from_min_size(egui::pos2(0.0, 70.0), egui::vec2(800.0, 500.0)),
            started: false,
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

    fn normalize_url(value: &str) -> String {
        let v = value.trim();
        if v.is_empty() { return "about:blank".into(); }
        if v.starts_with("http://") || v.starts_with("https://") ||
           v.starts_with("file://") || v.starts_with("about:") {
            v.to_string()
        } else if v.contains('.') && !v.contains(' ') {
            format!("https://{v}")
        } else {
            format!("https://www.google.com/search?q={}", v.replace(' ', "+"))
        }
    }

    fn bounds(&self) -> Rect {
        let r = self.content_rect;
        Rect {
            position: Position::Logical(LogicalPosition::new(r.min.x as f64, r.min.y as f64)),
            size: Size::Logical(LogicalSize::new(r.width().max(1.0) as f64, r.height().max(1.0) as f64)),
        }
    }

    fn create_webview(&mut self, frame: &eframe::Frame, idx: usize, url: &str) {
        let title = self.tabs[idx].title.clone();
        let pending = self.pending_tabs.clone();
        let bounds = self.bounds();
        let result = WebViewBuilder::with_web_context(&mut self.web_context)
            .with_url(url)
            .with_bounds(bounds)
            .with_document_title_changed_handler(move |t| {
                if let Ok(mut g) = title.lock() { *g = t; }
            })
            .with_new_window_req_handler(move |u| {
                if let Ok(mut g) = pending.lock() { g.push(u); }
                false
            })
            .build_as_child(frame);
        match result {
            Ok(wv) => {
                self.tabs[idx].webview = Some(wv);
                self.status = format!("Abrindo {url}");
            }
            Err(e) => self.status = format!("Erro ao criar a aba (WebView2 instalado?): {e}"),
        }
    }

    fn navigate(&mut self, frame: &eframe::Frame, raw: &str) {
        let url = Self::normalize_url(raw);
        let i = self.active_tab;
        if self.tabs[i].webview.is_some() {
            if let Some(wv) = &self.tabs[i].webview {
                let _ = wv.load_url(&url);
            }
        } else {
            self.create_webview(frame, i, &url);
        }
        self.tabs[i].url = url.clone();
        self.address = url;
    }

    fn new_tab_with(&mut self, frame: &eframe::Frame, url: Option<String>) {
        self.tabs.push(Tab::empty());
        self.active_tab = self.tabs.len() - 1;
        self.address.clear();
        if let Some(u) = url { self.navigate(frame, &u); }
    }

    fn close_tab(&mut self, i: usize) {
        if i < self.tabs.len() { self.tabs.remove(i); }
        if self.tabs.is_empty() { self.tabs.push(Tab::empty()); }
        self.active_tab = self.active_tab.min(self.tabs.len() - 1);
        if i < self.active_tab { self.active_tab = self.active_tab.saturating_sub(1); }
        self.address = self.tabs[self.active_tab].url.clone();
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
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // Links que pedem nova janela (target=_blank) viram novas abas
        let new_urls: Vec<String> = self.pending_tabs.lock().map(|mut g| g.drain(..).collect()).unwrap_or_default();
        for u in new_urls { self.new_tab_with(frame, Some(u)); }

        let overlay = self.settings_open || self.bookmarks_open;
        let mut go: Option<String> = None;
        let mut want_new_tab = false;
        let mut select: Option<usize> = None;
        let mut close: Option<usize> = None;
        let mut back = false;
        let mut forward = false;
        let mut reload = false;
        let mut home = false;
        let mut address_focused = false;

        let titles: Vec<String> = self.tabs.iter().map(|t| t.display_title()).collect();

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                for (i, title) in titles.iter().enumerate() {
                    if ui.selectable_label(i == self.active_tab, title).clicked() { select = Some(i); }
                    if ui.small_button("×").on_hover_text("Fechar aba").clicked() { close = Some(i); }
                    ui.add_space(6.0);
                }
                if ui.button("+").on_hover_text("Nova aba").clicked() { want_new_tab = true; }
            });
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                if ui.button("<").on_hover_text("Voltar").clicked() { back = true; }
                if ui.button(">").on_hover_text("Avançar").clicked() { forward = true; }
                if ui.button("↻").on_hover_text("Recarregar").clicked() { reload = true; }
                if ui.button("🏠").on_hover_text("Página inicial").clicked() { home = true; }
                let response = ui.add_sized([(ui.available_width() - 80.0).max(100.0), 28.0],
                    egui::TextEdit::singleline(&mut self.address).hint_text("Pesquisar ou digitar endereço"));
                address_focused = response.has_focus();
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    go = Some(self.address.clone());
                }
                if ui.button("★").on_hover_text("Favoritos").clicked() { self.bookmarks_open = !self.bookmarks_open; }
                if ui.button("⚙").on_hover_text("Configurações").clicked() { self.settings_open = true; }
            });
            ui.add_space(2.0);
        });

        // Área onde as abas (WebViews) ficam
        self.content_rect = ctx.available_rect();

        if !self.started {
            self.started = true;
            let h = self.settings.home_url.clone();
            if !h.trim().is_empty() { go = Some(h); }
        }

        if let Some(i) = select {
            self.active_tab = i;
            self.address = self.tabs[i].url.clone();
        }
        if let Some(i) = close { self.close_tab(i); }
        if want_new_tab {
            let h = self.settings.home_url.clone();
            self.new_tab_with(frame, if h.trim().is_empty() { None } else { Some(h) });
        }
        if back || forward || reload {
            if let Some(wv) = &self.tabs[self.active_tab].webview {
                if back { let _ = wv.evaluate_script("history.back()"); }
                if forward { let _ = wv.evaluate_script("history.forward()"); }
                if reload { let _ = wv.reload(); }
            }
        }
        if home { go = Some(self.settings.home_url.clone()); }

        let active_has_web = self.tabs[self.active_tab].webview.is_some();

        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(egui::Color32::from_rgb(69, 72, 75))).show(ctx, |ui| {
            if active_has_web && !overlay { return; }
            ui.vertical_centered(|ui| {
                ui.add_space(48.0);
                ui.label(egui::RichText::new("NEXUS").size(42.0).strong());
                ui.label(egui::RichText::new("Seu espaço na web.").size(16.0).color(egui::Color32::GRAY));
                ui.add_space(24.0);
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 420.0).max(0.0) / 2.0);
                    let r = ui.add_sized([420.0, 38.0], egui::TextEdit::singleline(&mut self.address).hint_text("O que você quer acessar?"));
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        go = Some(self.address.clone());
                    }
                });
                ui.add_space(20.0);
                if ui.button("Abrir página").clicked() { go = Some(self.address.clone()); }
                ui.add_space(26.0);
                ui.label(egui::RichText::new("ATALHOS").small().color(egui::Color32::GRAY));
                ui.horizontal_wrapped(|ui| {
                    for (name, url) in [("Google", "https://www.google.com"), ("YouTube", "https://www.youtube.com"), ("Brave Search", "https://search.brave.com"), ("GitHub", "https://github.com")] {
                        if ui.button(name).clicked() { go = Some(url.to_string()); }
                    }
                });
                ui.add_space(24.0);
                ui.label(egui::RichText::new(&self.status).small().color(egui::Color32::GRAY));
            });
        });

        if self.settings_open {
            let mut open = self.settings_open;
            let mut save = false;
            egui::Window::new("Configurações do Nexus").open(&mut open).show(ctx, |ui| {
                ui.label("Página inicial");
                ui.text_edit_singleline(&mut self.settings.home_url);
                if ui.button("Salvar configurações").clicked() { save = true; }
                ui.separator();
                ui.label("Dados do perfil ficam em data/profile.");
            });
            self.settings_open = open;
            if save { self.save_settings(); }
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
            if let Some(url) = chosen { go = Some(url); self.bookmarks_open = false; }
        }

        if let Some(u) = go { self.navigate(frame, &u); }

        // Mostrar só a aba ativa; esconder todas enquanto uma janela do egui estiver aberta
        let overlay = self.settings_open || self.bookmarks_open;
        let bounds = self.bounds();
        for (i, tab) in self.tabs.iter().enumerate() {
            if let Some(wv) = &tab.webview {
                let visible = i == self.active_tab && !overlay;
                let _ = wv.set_visible(visible);
                if visible { let _ = wv.set_bounds(bounds); }
            }
        }

        // Manter a barra de endereço sincronizada com a página atual
        if !address_focused {
            let i = self.active_tab;
            if let Some(wv) = &self.tabs[i].webview {
                if let Ok(u) = wv.url() {
                    if !u.is_empty() && u != self.address {
                        self.address = u.clone();
                        self.tabs[i].url = u;
                    }
                }
            }
        }

        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([700.0, 480.0])
            .with_title("Nexus Browser"),
        ..Default::default()
    };
    eframe::run_native("Nexus Browser", options, Box::new(|cc| {
        let mut v = egui::Visuals::dark();
        v.panel_fill = egui::Color32::from_rgb(43, 46, 48);
        v.extreme_bg_color = egui::Color32::from_rgb(93, 97, 99);
        v.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(93, 97, 99);
        v.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(110, 114, 116);
        let r = egui::CornerRadius::same(4);
        v.widgets.inactive.corner_radius = r;
        v.widgets.hovered.corner_radius = r;
        v.widgets.active.corner_radius = r;
        cc.egui_ctx.set_visuals(v);
        Ok(Box::new(NexusApp::load()))
    }))
}
