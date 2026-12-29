use egui::{CursorIcon, Key, Modifiers, PointerButton, Pos2};
use crate::{canvas::state::CanvasState, icons::Icon, tools::Tool};

pub struct DrawTool;

impl DrawTool {
    pub fn new() -> Self { Self }
}

impl Tool for DrawTool {
    fn id(&self) -> crate::tools::ToolId { crate::tools::ToolId::Draw }
    fn name(&self) -> &'static str { "Draw" }
    fn icon(&self) -> Icon { Icon::Pencil }
    fn shortcut(&self) -> Option<(Key, Modifiers)> { Some((Key::B, Modifiers::default())) }
    fn cursor(&self) -> CursorIcon { CursorIcon::Crosshair }

    fn on_pointer_down(&mut self, state: &mut CanvasState, pos: Pos2, _: PointerButton) -> bool {
        state.push_point(pos);
        true
    }

    fn on_pointer_move(&mut self, state: &mut CanvasState, pos: Pos2) -> bool {
        state.push_point(pos);
        true
    }

    fn on_pointer_up(&mut self, state: &mut CanvasState, _: Pos2, _: PointerButton) -> bool {
        state.finish_stroke();
        true
    }
}