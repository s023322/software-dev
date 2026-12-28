use egui::{FontData, FontDefinitions, FontTweak, Frame, epaint::text::VariationCoords, vec2};

use crate::{
    canvas::Canvas,
    ui::design::{Palette, apply_design},
};

/// We derive Deserialize/Serialize so we can persist app state on shutdown.
#[derive(serde::Deserialize, serde::Serialize, Default)]
#[serde(default)] // if we add new fields, give them default values when deserializing old state
pub struct SWApp {
    #[serde(skip)]
    canvas: Canvas,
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

        fonts.font_data.insert(
            "general sans".to_owned(),
            std::sync::Arc::new(
                FontData::from_static(include_bytes!("../fonts/GeneralSans-Variable.ttf")).tweak(
                    FontTweak {
                        coords: VariationCoords::new([("wght", 450.0)]),
                        ..Default::default()
                    },
                ),
            ),
        );
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .expect("font failed to load")
            .insert(0, "general sans".to_owned());

        cc.egui_ctx.set_fonts(fonts);

        let palette = Palette::from_theme(true);
        apply_design(&cc.egui_ctx, palette);

        // Load previous app state (if any).
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        }
    }
}

impl eframe::App for SWApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.canvas.handle_shortcuts(ui.ctx());

        egui::Panel::top("top_panel").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().button_padding = vec2(8.0, 4.0);
                    ui.menu_button("File", |ui| {
                        ui.spacing_mut().button_padding = vec2(8.0, 4.0);
                        if ui.button("Quit").clicked() {
                            ui.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    self.canvas.ui_menu(ui);
                });
            });
        });

        self.canvas.ui_sidebar(ui);

        egui::CentralPanel::default()
            .frame(Frame::default().fill(ui.style().visuals.window_fill()))
            .show(ui, |ui| {
                self.canvas.ui_content(ui);
            });
    }
}
