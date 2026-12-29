use egui::{Color32, CursorIcon, Key, Modifiers, Painter, PointerButton, Pos2, Rect, Stroke, Ui, Vec2};
use egui::emath::RectTransform;
use crate::{canvas::state::{CanvasState, Line, Selection}, icons::Icon, tools::Tool};

pub struct SelectTool {
    drag_start: Option<Pos2>,
    drag_current: Option<Pos2>,
    selecting: bool,
}

impl SelectTool {
    pub fn new() -> Self { Self { drag_start: None, drag_current: None, selecting: false } }
}

impl Tool for SelectTool {
    fn id(&self) -> crate::tools::ToolId { crate::tools::ToolId::Select }
    fn name(&self) -> &'static str { "Select" }
    fn icon(&self) -> Icon { Icon::Select }
    fn shortcut(&self) -> Option<(Key, Modifiers)> { Some((Key::V, Modifiers::default())) }
    fn cursor(&self) -> CursorIcon { CursorIcon::Default }

    fn on_pointer_down(&mut self, state: &mut CanvasState, pos: Pos2, button: PointerButton) -> bool {
        if button == PointerButton::Primary {
            self.drag_start = Some(pos);
            self.drag_current = Some(pos);
            self.selecting = true;
            state.selection = None;
            true
        } else {
            false
        }
    }

    fn on_pointer_move(&mut self, state: &mut CanvasState, pos: Pos2) -> bool {
        if self.selecting {
            self.drag_current = Some(pos);
            self.update_selection(state);
            true
        } else {
            false
        }
    }

    fn on_pointer_up(&mut self, state: &mut CanvasState, pos: Pos2, button: PointerButton) -> bool {
        if button == PointerButton::Primary && self.selecting {
            self.drag_current = Some(pos);
            self.update_selection(state);
            self.selecting = false;
            true
        } else {
            false
        }
    }

    fn on_key_down(&mut self, state: &mut CanvasState, key: Key, mods: Modifiers) -> bool {
        if key == Key::Delete || key == Key::Backspace {
            if state.selection.is_some() {
                self.delete_selection(state);
                true
            } else {
                false
            }
        } else if key == Key::A && mods.command {
            self.select_all(state);
            true
        } else if key == Key::Escape {
            state.selection = None;
            true
        } else {
            false
        }
    }

    fn paint_overlay(&self, painter: &Painter, state: &CanvasState, to_screen: RectTransform) {
        // Draw selection rectangle
        if let (Some(start), Some(current)) = (self.drag_start, self.drag_current) {
            let rect = Rect::from_two_pos(start, current);
            let screen_rect = to_screen.transform_rect(rect);
            painter.rect_stroke(screen_rect, 0.0, Stroke::new(1.0, Color32::from_rgb(0, 122, 255)), egui::StrokeKind::Inside);
            painter.rect_filled(screen_rect, 0.0, Color32::from_rgba_unmultiplied(0, 122, 255, 30));
        }

        // Draw selection handles for selected lines
        if let Some(sel) = &state.selection {
            for &idx in &sel.line_indices {
                if let Some(line) = state.lines.get(idx) {
                    self.draw_selection_handles(painter, line, to_screen);
                }
            }
        }
    }

    fn ui_options(&mut self, ui: &mut Ui, state: &mut CanvasState) {
        if state.selection.is_some() {
            ui.separator();
            ui.label("Selection:");
            if ui.button("Delete").clicked() {
                self.delete_selection(state);
            }
            if ui.button("Deselect").clicked() {
                state.selection = None;
            }
        }
    }
}

impl SelectTool {
    fn update_selection(&mut self, state: &mut CanvasState) {
        let Some(start) = self.drag_start else { return };
        let Some(current) = self.drag_current else { return };
        let rect = Rect::from_two_pos(start, current);
        
        let mut selected = Vec::new();
        for (idx, line) in state.lines.iter().enumerate() {
            if line.points.iter().any(|p| rect.contains(*p)) {
                selected.push(idx);
            }
        }
        
        if !selected.is_empty() {
            state.selection = Some(Selection { line_indices: selected, bounds: rect });
        } else {
            state.selection = None;
        }
    }

    fn delete_selection(&self, state: &mut CanvasState) {
        if let Some(sel) = state.selection.take() {
            // Remove in reverse order to keep indices valid
            for &idx in sel.line_indices.iter().rev() {
                state.lines.remove(idx);
            }
            state.undo_stack.clear();
        }
    }

    fn select_all(&self, state: &mut CanvasState) {
        let indices: Vec<usize> = (0..state.lines.len()).collect();
        if !indices.is_empty() {
            let bounds = state.lines.iter()
                .flat_map(|l| l.points.iter())
                .fold(Rect::NOTHING, |acc, p| acc.union(Rect::from_min_size(*p, Vec2::ZERO)));
            state.selection = Some(Selection { line_indices: indices, bounds });
        }
    }

    fn draw_selection_handles(&self, painter: &Painter, line: &Line, to_screen: RectTransform) {
        for p in &line.points {
            let screen_p = to_screen * *p;
            painter.circle_filled(screen_p, 4.0, Color32::from_rgb(0, 122, 255));
            painter.circle_stroke(screen_p, 4.0, Stroke::new(1.0, Color32::WHITE));
        }
    }
}