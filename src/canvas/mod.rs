mod renderer;
mod state;

use egui::{Button, Frame, Margin, Panel, Response, Sense, Ui, vec2};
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
            .exact_size(48.0)
            .resizable(false)
            .frame(
                Frame::default()
                    .inner_margin(Margin::same(8))
                    .fill(ui.style().visuals.panel_fill),
            )
            .show(ui, |ui| {
                ui.add(Button::image(Icon::Pencil.img()).image_tint_follows_text_color(true));
                ui.add(Button::image(Icon::Eraser.img()).image_tint_follows_text_color(true));
                ui.separator();
                if ui
                    .add_enabled(
                        self.state.can_undo(),
                        Button::image(Icon::Undo.img()).image_tint_follows_text_color(true),
                    )
                    .clicked()
                {
                    self.state.undo();
                }
                if ui
                    .add_enabled(
                        self.state.can_redo(),
                        Button::image(Icon::Redo.img()).image_tint_follows_text_color(true),
                    )
                    .clicked()
                {
                    self.state.redo();
                }
            })
            .response
    }

    pub fn ui_content(&mut self, ui: &mut Ui) -> Response {
        let (mut response, painter) =
            ui.allocate_painter(ui.available_size_before_wrap(), Sense::drag());

        let to_screen = renderer::viewport_transform(response.rect);
        let from_screen = to_screen.inverse();

        self.state.active_line();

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
        ui.scope(|ui| {
            ui.menu_button("Edit", |ui| {
                ui.spacing_mut().button_padding = vec2(8.0, 4.0);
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
