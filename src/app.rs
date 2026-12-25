use egui::{Color32, CornerRadius, FontData, FontDefinitions, Visuals};

use crate::canvas::Canvas;

/// We derive Deserialize/Serialize so we can persist app state on shutdown.
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)] // if we add new fields, give them default values when deserializing old state
pub struct SWApp {
    #[serde(skip)]
    canvas: Canvas,
}

impl Default for SWApp {
    fn default() -> Self {
        Self {
            canvas: Canvas::default(),
        }
    }
}

impl SWApp {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.

        egui_extras::install_image_loaders(&cc.egui_ctx);

        let mut fonts = FontDefinitions::default();
        fonts.font_data.insert(
            "karma".to_owned(),
            std::sync::Arc::new(FontData::from_static(include_bytes!(
                "../fonts/Karma-Variable.ttf"
            ))),
        );
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .expect("font failed to load")
            .insert(0, "karma".to_owned());

        cc.egui_ctx.set_fonts(fonts);

        let mut visuals = Visuals::dark();
        visuals.override_text_color = Some(Color32::from_rgb(226, 240, 240));
        visuals.window_fill = Color32::from_rgb(10, 23, 22);
        visuals.panel_fill = Color32::from_rgb(10, 23, 22);
        visuals.extreme_bg_color = Color32::from_rgb(10, 23, 22);

        // Resting state
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(23, 51, 49);
        visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(23, 51, 49);
        visuals.widgets.inactive.bg_stroke.color = Color32::TRANSPARENT;

        // Hover state
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(37, 84, 81);
        visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(37, 84, 81);
        visuals.widgets.hovered.bg_stroke.color = Color32::from_rgb(37, 84, 81);

        // Pressed / active state
        visuals.widgets.active.bg_fill = Color32::from_rgb(31, 71, 68);
        visuals.widgets.active.weak_bg_fill = Color32::from_rgb(31, 71, 68);
        visuals.widgets.active.bg_stroke.color = Color32::from_rgb(31, 71, 68);

        visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
        visuals.widgets.active.corner_radius = CornerRadius::same(8);

        cc.egui_ctx.set_visuals(visuals);

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        }
    }
}

impl eframe::App for SWApp {
    /// Called by the framework to save state before shutdown.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    /// Called each time the UI needs repainting, which may be many times per second.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.canvas.handle_shortcuts(ui.ctx());

        egui::Panel::top("top_panel").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Quit").clicked() {
                        ui.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                self.canvas.ui_menu(ui);
            });
        });

        self.canvas.ui_sidebar(ui);

        egui::CentralPanel::default().show(ui, |ui| {
            self.canvas.ui_content(ui);
        });
    }
}
