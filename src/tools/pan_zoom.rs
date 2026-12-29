use egui::{CursorIcon, Key, Modifiers, Painter, PointerButton, Pos2, Ui, Vec2};
use egui::emath::RectTransform;
use crate::{canvas::state::CanvasState, icons::Icon, tools::Tool};

pub struct PanZoomTool {
    panning: bool,
    last_pos: Option<Pos2>,
}

impl PanZoomTool {
    pub fn new() -> Self { Self { panning: false, last_pos: None } }
}

impl Tool for PanZoomTool {
    fn id(&self) -> crate::tools::ToolId { crate::tools::ToolId::PanZoom }
    fn name(&self) -> &'static str { "Pan/Zoom" }
    fn icon(&self) -> Icon { Icon::Pan }
    fn shortcut(&self) -> Option<(Key, Modifiers)> { Some((Key::H, Modifiers::default())) }
    fn cursor(&self) -> CursorIcon { CursorIcon::Grab }

    fn on_pointer_down(&mut self, state: &mut CanvasState, pos: Pos2, button: PointerButton) -> bool {
        if button == PointerButton::Middle || (button == PointerButton::Primary && (state.modifiers.command || state.modifiers.ctrl)) {
            self.panning = true;
            self.last_pos = Some(pos);
            true
        } else {
            false
        }
    }

    fn on_pointer_move(&mut self, state: &mut CanvasState, pos: Pos2) -> bool {
        if self.panning {
            if let Some(last) = self.last_pos {
                let delta = pos - last;
                state.viewport_offset += delta;
                self.last_pos = Some(pos);
            }
            true
        } else {
            false
        }
    }

    fn on_pointer_up(&mut self, _state: &mut CanvasState, _pos: Pos2, button: PointerButton) -> bool {
        if button == PointerButton::Middle || button == PointerButton::Primary {
            self.panning = false;
            self.last_pos = None;
            true
        } else {
            false
        }
    }

    fn on_key_down(&mut self, state: &mut CanvasState, key: Key, mods: Modifiers) -> bool {
        match key {
            Key::Equals | Key::Plus => {
                if mods.command || mods.ctrl {
                    state.zoom = (state.zoom * 1.2).min(10.0);
                    true
                } else { false }
            }
            Key::Minus => {
                if mods.command || mods.ctrl {
                    state.zoom = (state.zoom / 1.2).max(0.1);
                    true
                } else { false }
            }
            Key::Num0 => {
                if mods.command || mods.ctrl {
                    state.zoom = 1.0;
                    state.viewport_offset = Vec2::ZERO;
                    true
                } else { false }
            }
            _ => false,
        }
    }

    fn paint_overlay(&self, painter: &Painter, state: &CanvasState, _to_screen: RectTransform) {
        // Show zoom level indicator
        let text = format!("{:.0}%", state.zoom * 100.0);
        painter.text(
            Pos2::new(10.0, 10.0),
            egui::Align2::LEFT_TOP,
            text,
            egui::FontId::proportional(14.0),
            egui::Color32::GRAY,
        );
    }

    fn ui_options(&mut self, ui: &mut Ui, state: &mut CanvasState) {
        ui.separator();
        ui.label("Pan/Zoom");
        ui.add(egui::Slider::new(&mut state.zoom, 0.1..=10.0).text("Zoom"));
        if ui.button("Reset View").clicked() {
            state.zoom = 1.0;
            state.viewport_offset = Vec2::ZERO;
        }
    }
}