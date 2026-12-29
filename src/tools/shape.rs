use egui::{Color32, CursorIcon, Key, Modifiers, Painter, PointerButton, Pos2, Shape, Stroke, Ui};
use egui::emath::RectTransform;
use crate::{canvas::state::{CanvasState, Line}, icons::Icon, tools::{Tool, ShapeKind}};

pub struct ShapeTool {
    kind: ShapeKind,
    start: Option<Pos2>,
    current: Option<Pos2>,
    drawing: bool,
}

impl ShapeTool {
    pub fn new(kind: ShapeKind) -> Self {
        Self { kind, start: None, current: None, drawing: false }
    }
}

impl Tool for ShapeTool {
    fn id(&self) -> crate::tools::ToolId { crate::tools::ToolId::Shape(self.kind) }
    
    fn name(&self) -> &'static str {
        match self.kind {
            ShapeKind::Rect => "Rectangle",
            ShapeKind::Ellipse => "Ellipse",
            ShapeKind::Line => "Line",
            ShapeKind::Arrow => "Arrow",
        }
    }

    fn icon(&self) -> Icon {
        match self.kind {
            ShapeKind::Rect => Icon::Rectangle,
            ShapeKind::Ellipse => Icon::Ellipse,
            ShapeKind::Line => Icon::Line,
            ShapeKind::Arrow => Icon::Arrow,
        }
    }

    fn shortcut(&self) -> Option<(Key, Modifiers)> {
        match self.kind {
            ShapeKind::Rect => Some((Key::R, Modifiers::default())),
            ShapeKind::Ellipse => Some((Key::O, Modifiers::default())),
            ShapeKind::Line => Some((Key::L, Modifiers::default())),
            ShapeKind::Arrow => Some((Key::A, Modifiers::default())),
        }
    }

    fn cursor(&self) -> CursorIcon { CursorIcon::Crosshair }

    fn on_pointer_down(&mut self, _state: &mut CanvasState, pos: Pos2, button: PointerButton) -> bool {
        if button == PointerButton::Primary {
            self.start = Some(pos);
            self.current = Some(pos);
            self.drawing = true;
            true
        } else {
            false
        }
    }

    fn on_pointer_move(&mut self, _state: &mut CanvasState, pos: Pos2) -> bool {
        if self.drawing {
            self.current = Some(pos);
            true
        } else {
            false
        }
    }

    fn on_pointer_up(&mut self, state: &mut CanvasState, pos: Pos2, button: PointerButton) -> bool {
        if button == PointerButton::Primary && self.drawing {
            self.current = Some(pos);
            self.commit_shape(state);
            self.drawing = false;
            self.start = None;
            self.current = None;
            true
        } else {
            false
        }
    }

    fn paint_overlay(&self, painter: &Painter, _state: &CanvasState, to_screen: RectTransform) {
        if let (Some(start), Some(current)) = (self.start, self.current) {
            self.draw_preview(painter, start, current, to_screen);
        }
    }

    fn ui_options(&mut self, ui: &mut Ui, _state: &mut CanvasState) {
        ui.separator();
        ui.label(format!("Tool: {}", self.name()));
    }
}

impl ShapeTool {
    fn commit_shape(&self, state: &mut CanvasState) {
        let Some(start) = self.start else { return };
        let Some(current) = self.current else { return };
        
        let points = match self.kind {
            ShapeKind::Rect => self.rect_points(start, current),
            ShapeKind::Ellipse => self.ellipse_points(start, current),
            ShapeKind::Line => vec![start, current],
            ShapeKind::Arrow => self.arrow_points(start, current),
        };

        if points.len() >= 2 {
            let mut line = Line {
                points,
                stroke: state.stroke,
            };
            // Close the shape for rect/ellipse
            if matches!(self.kind, ShapeKind::Rect | ShapeKind::Ellipse) {
                line.points.push(line.points[0]);
            }
            state.lines.push(line);
            state.undo_stack.clear();
        }
    }

    fn rect_points(&self, start: Pos2, end: Pos2) -> Vec<Pos2> {
        let min = Pos2::new(start.x.min(end.x), start.y.min(end.y));
        let max = Pos2::new(start.x.max(end.x), start.y.max(end.y));
        vec![
            Pos2::new(min.x, min.y),
            Pos2::new(max.x, min.y),
            Pos2::new(max.x, max.y),
            Pos2::new(min.x, max.y),
        ]
    }

    fn ellipse_points(&self, start: Pos2, end: Pos2) -> Vec<Pos2> {
        let center = Pos2::new((start.x + end.x) * 0.5, (start.y + end.y) * 0.5);
        let rx = (end.x - start.x).abs() * 0.5;
        let ry = (end.y - start.y).abs() * 0.5;
        
        const SEGMENTS: usize = 32;
        (0..=SEGMENTS).map(|i| {
            let angle = (i as f32 / SEGMENTS as f32) * std::f32::consts::TAU;
            Pos2::new(center.x + rx * angle.cos(), center.y + ry * angle.sin())
        }).collect()
    }

    fn arrow_points(&self, start: Pos2, end: Pos2) -> Vec<Pos2> {
        let dir = (end - start).normalized();
        let perp = egui::Vec2::new(-dir.y, dir.x);
        let head_len = 15.0;
        let head_width = 8.0;
        
        let tip = end;
        let base1 = end - dir * head_len + perp * head_width;
        let base2 = end - dir * head_len - perp * head_width;
        
        vec![start, end, base1, tip, base2]
    }

    fn draw_preview(&self, painter: &Painter, start: Pos2, end: Pos2, to_screen: RectTransform) {
        let stroke = Stroke::new(2.0, Color32::from_rgb(0, 122, 255));
        let points = match self.kind {
            ShapeKind::Rect => self.rect_points(start, end),
            ShapeKind::Ellipse => self.ellipse_points(start, end),
            ShapeKind::Line => vec![start, end],
            ShapeKind::Arrow => self.arrow_points(start, end),
        };
        
        let screen_points: Vec<Pos2> = points.iter().map(|p| to_screen * *p).collect();
        
        if matches!(self.kind, ShapeKind::Rect | ShapeKind::Ellipse) && screen_points.len() >= 2 {
            // Close the loop for preview
            let mut closed = screen_points.clone();
            closed.push(screen_points[0]);
            painter.add(Shape::line(closed, stroke));
        } else {
            painter.add(Shape::line(screen_points, stroke));
        }
    }
}