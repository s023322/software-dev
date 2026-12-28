use egui::{Color32, Pos2, Stroke};

#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Line {
    pub points: Vec<Pos2>,
    pub stroke: Stroke,
}

#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct CanvasState {
    pub lines: Vec<Line>,
    pub undo_stack: Vec<Line>,
    pub stroke: Stroke,
}

impl Default for CanvasState {
    fn default() -> Self {
        Self {
            lines: Default::default(),
            undo_stack: Default::default(),
            stroke: Stroke::new(1.0, Color32::from_rgb(25, 200, 100)),
        }
    }
}

impl CanvasState {
    pub fn clear(&mut self) {
        self.lines.clear();
    }

    pub fn can_undo(&mut self) -> bool {
        self.lines.len() > 1
    }

    pub fn undo(&mut self) {
        if self.can_undo() {
            self.undo_stack
                .push(self.lines.remove(self.lines.len() - 2));
        }
    }

    pub fn can_redo(&mut self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn redo(&mut self) {
        if self.can_redo() {
            let current = self.lines.pop();
            self.lines.push(
                self.undo_stack
                    .pop()
                    .expect("failed to redo: undo stack empty"),
            );
            self.lines.push(current.expect("failed to redo: no lines"));
        }
    }

    pub fn active_line(&mut self) -> &mut Line {
        if self.lines.is_empty() {
            self.lines.push(Line {
                points: vec![],
                stroke: self.stroke,
            });
        }
        self.lines.last_mut().expect("failed to get last line")
    }

    pub fn push_point(&mut self, pos: Pos2) -> bool {
        let stroke = self.stroke;
        let current = self.active_line();
        if current.points.last() != Some(&pos) {
            current.points.push(pos);
            current.stroke = stroke;
            return true;
        }
        false
    }

    pub fn finish_stroke(&mut self) -> bool {
        if let Some(last) = self.lines.last()
            && !last.points.is_empty()
        {
            self.undo_stack.clear();
            self.lines.push(Line {
                points: Vec::new(),
                stroke: self.stroke,
            });
            return true;
        }
        false
    }
}
