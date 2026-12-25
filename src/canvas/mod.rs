mod renderer;
mod state;

use egui::{Align, Button, Layout, NumExt, Panel, Response, Sense, Ui, vec2};
pub use state::CanvasState;

use crate::icons::Icon;

#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Canvas {
    state: CanvasState,
}

impl Default for Canvas {
    fn default() -> Self {
        Self::new(CanvasState::default())
    }
}

impl Canvas {
    pub fn new(state: CanvasState) -> Self {
        Self { state }
    }

    pub fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        ctx.input_mut(|i| {
            if i.key_pressed(egui::Key::Z) && i.modifiers.command {
                if i.modifiers.shift {
                    self.state.redo();
                } else {
                    self.state.undo();
                }
            } else if i.key_pressed(egui::Key::Y) && !i.modifiers.shift {
                self.state.redo();
            }
        });
    }

    pub fn ui_sidebar(&mut self, ui: &mut Ui) -> Response {
        Panel::left("tools")
            .show(ui, |ui| {
                ui.add(Button::image(Icon::Pencil.img()).min_size([32.0, 32.0].into()));

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    if ui
                        .add_enabled(
                            self.state.can_undo(),
                            Button::image(Icon::Undo.img()).min_size([32.0, 32.0].into()),
                        )
                        .clicked()
                    {
                        self.state.undo();
                    }
                    if ui
                        .add_enabled(
                            self.state.can_redo(),
                            Button::image(Icon::Redo.img()).min_size([32.0, 32.0].into()),
                        )
                        .clicked()
                    {
                        self.state.redo();
                    }
                });
            })
            .response
    }

    pub fn ui_content(&mut self, ui: &mut Ui) -> Response {
        let (mut response, painter) =
            ui.allocate_painter(ui.available_size_before_wrap(), Sense::drag());

        let to_screen = renderer::viewport_transform(response.rect);
        let from_screen = to_screen.inverse();

        let _ = self.state.active_line();

        let changed = if let Some(pointer_pos) = response.interact_pointer_pos() {
            let canvas_pos = from_screen * pointer_pos;
            self.state.push_point(canvas_pos)
        } else {
            self.state.finish_stroke()
        };

        if changed {
            response.mark_changed();
        }

        renderer::paint(&painter, &self.state);

        response
    }

    pub fn ui_menu(&mut self, ui: &mut Ui) -> Response {
        ui.horizontal(|ui| {
            ui.menu_button("Edit", |ui| {
                if ui
                    .add_enabled(self.state.can_undo(), Button::new("Undo"))
                    .clicked()
                {
                    self.state.undo();
                }
                if ui
                    .add_enabled(self.state.can_redo(), Button::new("Redo"))
                    .clicked()
                {
                    self.state.redo();
                }
                if ui
                    .add_enabled(self.state.can_undo(), Button::new("Clear"))
                    .clicked()
                {
                    self.state.clear();
                }
            });
        })
        .response
    }
}
