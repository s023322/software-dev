use egui::{Color32, Modifiers, Pos2, Rect, Stroke, Vec2};

#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Default)]
pub struct Line {
    pub points: Vec<Pos2>,
    pub stroke: Stroke,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Selection {
    pub line_indices: Vec<usize>,
    pub bounds: Rect,
}

impl Default for Selection {
    fn default() -> Self {
        Self {
            line_indices: Vec::new(),
            bounds: Rect::NOTHING,
        }
    }
}

#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct CanvasState {
    pub lines: Vec<Line>,
    pub undo_stack: Vec<Line>,
    pub active_line: Line,
    pub stroke: Stroke,
    pub selection: Option<Selection>,
    pub viewport_offset: Vec2,
    pub zoom: f32,
    #[cfg_attr(feature = "serde", serde(skip))]
    pub modifiers: Modifiers,
}

impl Default for CanvasState {
    fn default() -> Self {
        let stroke = Stroke::new(1.0, Color32::from_rgb(25, 200, 100));
        Self {
            lines: Default::default(),
            undo_stack: Default::default(),
            active_line: Line {
                points: vec![],
                stroke,
            },
            stroke,
            selection: None,
            viewport_offset: Vec2::ZERO,
            zoom: 1.0,
            modifiers: Modifiers::default(),
        }
    }
}

impl CanvasState {
    pub fn clear(&mut self) {
        self.lines.clear();
        self.undo_stack.clear();
        self.active_line.points.clear();
        self.selection = None;
        self.viewport_offset = Vec2::ZERO;
        self.zoom = 1.0;
    }

    pub fn can_undo(&self) -> bool {
        !self.lines.is_empty()
    }

    pub fn undo(&mut self) {
        if self.can_undo() {
            let last = self.lines.pop().expect("failed to undo: no lines");
            self.undo_stack.push(last);
        }
    }

    pub fn can_redo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn redo(&mut self) {
        if self.can_redo() {
            let last = self.undo_stack.pop().expect("failed to redo: undo stack empty");
            self.lines.push(last);
        }
    }

    pub fn push_point(&mut self, pos: Pos2) -> bool {
        if self.active_line.points.last() != Some(&pos) {
            self.active_line.points.push(pos);
            self.active_line.stroke = self.stroke;
            return true;
        }
        false
    }

    pub fn finish_stroke(&mut self) -> bool {
        if !self.active_line.points.is_empty() {
            self.undo_stack.clear();
            let finished = std::mem::take(&mut self.active_line);
            self.active_line.stroke = self.stroke;
            self.lines.push(finished);
            return true;
        }
        false
    }

    /// Returns all lines including the active (in-progress) one for rendering.
    pub fn all_lines(&self) -> impl Iterator<Item = &Line> {
        self.lines.iter().chain(std::iter::once(&self.active_line))
    }
}
