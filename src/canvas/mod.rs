mod renderer;
mod state;

use egui::{Button, Response, Sense, Ui};
pub use state::CanvasState;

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

    pub fn ui_control(&mut self, ui: &mut Ui) -> Response {
        ui.horizontal(|ui| {
            ui.add(&mut self.state.stroke);
            ui.separator();
            if ui.button("Clear Painting").clicked() {
                self.state.clear();
            }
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
}
