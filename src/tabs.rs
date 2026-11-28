use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Rect, Sense, Vec2, pos2};

pub struct Tab {
    pub title: String,
    pub url: String,
}

pub enum TabAction {
    Select(usize),
    Close(usize),
    New,
    OpenUrl(String),
    AddExtension,
    RemoveExtension(usize),
}

const ACTIVE: Color32 = Color32::from_rgb(53, 54, 58);
const HOVER: Color32 = Color32::from_rgb(44, 45, 49);
const ACCENT: Color32 = Color32::from_rgb(138, 180, 248);

pub fn tab_bar(
    ui: &mut egui::Ui,
    tabs: &[Tab],
    active: usize,
    extensions: &[String],
) -> Option<TabAction> {
    let mut action = None;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);

        for (i, tab) in tabs.iter().enumerate() {
            let is_active = i == active;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(180.0, 30.0), Sense::click());
            let hovered = resp.hovered();

            let fill = if is_active {
                ACTIVE
            } else if hovered {
                HOVER
            } else {
                Color32::TRANSPARENT
            };
            ui.painter().rect_filled(rect, CornerRadius::same(8), fill);

            if is_active {
                let line = Rect::from_min_size(
                    pos2(rect.left() + 12.0, rect.bottom() - 2.0),
                    Vec2::new(rect.width() - 24.0, 2.0),
                );
                ui.painter().rect_filled(line, CornerRadius::same(1), ACCENT);
            }

            let mut title = tab.title.clone();
            if title.chars().count() > 18 {
                title = title.chars().take(17).collect::<String>() + "…";
            }
            ui.painter().text(
                pos2(rect.left() + 12.0, rect.center().y),
                Align2::LEFT_CENTER,
                title,
                FontId::proportional(13.0),
                if is_active { Color32::WHITE } else { Color32::from_gray(170) },
            );

            // botão fechar
            let close_rect = Rect::from_center_size(
                pos2(rect.right() - 16.0, rect.center().y),
                Vec2::splat(18.0),
            );
            let close_resp = ui.interact(close_rect, ui.id().with(("close", i)), Sense::click());
            if is_active || hovered {
                if close_resp.hovered() {
                    ui.painter()
                        .circle_filled(close_rect.center(), 9.0, Color32::from_white_alpha(30));
                }
                ui.painter().text(
                    close_rect.center(),
                    Align2::CENTER_CENTER,
                    "✖",
                    FontId::proportional(10.0),
                    Color32::from_gray(200),
                );
            }

            if close_resp.clicked() {
                action = Some(TabAction::Close(i));
            } else if resp.clicked() {
                action = Some(TabAction::Select(i));
            }
        }

        // botão +
        if ui
            .add(egui::Button::new("＋").corner_radius(CornerRadius::same(8)).frame(false))
            .clicked()
        {
            action = Some(TabAction::New);
        }

        // menu de extensões (à direita)
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.menu_button("🧩", |ui| {
                ui.set_min_width(260.0);
                ui.label("Extensões do Chrome");
                ui.separator();

                if ui.button("📂 Carregar extensão (pasta)").clicked() {
                    action = Some(TabAction::AddExtension);
                    ui.close_menu();
                }
                if ui.button("🛒 Abrir Chrome Web Store").clicked() {
                    action = Some(TabAction::OpenUrl("https://chromewebstore.google.com/".into()));
                    ui.close_menu();
                }

                if !extensions.is_empty() {
                    ui.separator();
                    for (i, path) in extensions.iter().enumerate() {
                        let name = std::path::Path::new(path)
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| path.clone());
                        ui.horizontal(|ui| {
                            ui.label(name);
                            if ui.small_button("remover").clicked() {
                                action = Some(TabAction::RemoveExtension(i));
                            }
                        });
                    }
                    ui.separator();
                    ui.weak("Reinicie o navegador para aplicar.");
                }
            });
        });
    });

    action
}
