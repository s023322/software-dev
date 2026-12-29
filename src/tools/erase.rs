use egui::{CursorIcon, Key, Modifiers, Painter, PointerButton, Pos2, Stroke};
use egui::emath::RectTransform;
use crate::{canvas::state::CanvasState, icons::Icon, tools::Tool};

const ERASE_RADIUS: f32 = 20.0;

pub struct EraseTool;

impl EraseTool {
    pub fn new() -> Self { Self }
}

impl Tool for EraseTool {
    fn id(&self) -> crate::tools::ToolId { crate::tools::ToolId::Erase }
    fn name(&self) -> &'static str { "Erase" }
    fn icon(&self) -> Icon { Icon::Eraser }
    fn shortcut(&self) -> Option<(Key, Modifiers)> { Some((Key::E, Modifiers::default())) }
    fn cursor(&self) -> CursorIcon { CursorIcon::Cell }

    fn on_pointer_down(&mut self, state: &mut CanvasState, pos: Pos2, _: PointerButton) -> bool {
        self.erase_at(state, pos);
        true
    }

    fn on_pointer_move(&mut self, state: &mut CanvasState, pos: Pos2) -> bool {
        self.erase_at(state, pos);
        true
    }

    fn on_pointer_up(&mut self, _: &mut CanvasState, _: Pos2, _: PointerButton) -> bool {
        true
    }
}

impl EraseTool {
    fn erase_at(&self, state: &mut CanvasState, pos: Pos2) {
        // Remove entire lines that have any point within erase radius
        state.lines.retain(|line| {
            !line.points.iter().any(|p| p.distance(pos) <= ERASE_RADIUS)
        });
        // Erase from active line (point-by-point since it's in progress)
        state.active_line.points.retain(|p| p.distance(pos) > ERASE_RADIUS);
        // Clear undo stack since we modified history
        state.undo_stack.clear();
    }

    pub fn paint_overlay(&self, painter: &Painter, _state: &CanvasState, to_screen: RectTransform, pos: Pos2) {
        let screen_pos = to_screen * pos;
        painter.circle_stroke(screen_pos, ERASE_RADIUS, Stroke::new(2.0, egui::Color32::from_rgb(255, 100, 100)));
    }
}