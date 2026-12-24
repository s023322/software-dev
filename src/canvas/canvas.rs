use egui::{Color32, Pos2, Rect, Sense, Stroke, Ui, emath};

struct Line {
    points: Vec<Pos2>,
    stroke: Stroke,
}

#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Canvas {
    lines: Vec<Line>,
    stroke: Stroke,
}

impl Default for Canvas {
    fn default() -> Self {
        Self {
            lines: Default::default(),
            stroke: Stroke::new(1.0, Color32::from_rgb(25, 200, 100)),
        }
    }
}

fn smooth_points(pts: Vec<Pos2>) -> Vec<Pos2> {
    if pts.len() < 3 {
        return pts.to_vec();
    }

    let mut out = Vec::with_capacity(pts.len() * 6);
    out.push(pts[0]);

    for window in pts.windows(3) {
        let p0 = window[0];
        let p1 = window[1];
        let p2 = window[2];

        let m1 = egui::pos2((p0.x + p1.x) * 0.5, (p0.y + p1.y) * 0.5);
        let m2 = egui::pos2((p1.x + p2.x) * 0.5, (p1.y + p2.y) * 0.5);

        let screen_len = m1.distance(m2); // * zoom;
        let steps = (screen_len / 6.0).round().clamp(2.0, 12.0) as usize;

        for i in 0..steps {
            let t = i as f32 / steps as f32;
            let u = 1.0 - t;
            let x = u * u * m1.x + 2.0 * u * t * p1.x + t * t * m2.x;
            let y = u * u * m1.y + 2.0 * u * t * p1.y + t * t * m2.y;
            out.push(egui::pos2(x, y));
        }
    }

    out.push(*pts.last().unwrap());
    out
}

impl Canvas {
    pub fn ui_control(&mut self, ui: &mut egui::Ui) -> egui::Response {
        ui.horizontal(|ui| {
            ui.add(&mut self.stroke);
            ui.separator();
            if ui.button("Clear Painting").clicked() {
                self.lines.clear();
            }
        })
        .response
    }

    pub fn ui_content(&mut self, ui: &mut Ui) -> egui::Response {
        let (mut response, painter) =
            ui.allocate_painter(ui.available_size_before_wrap(), Sense::drag());

        let to_screen = emath::RectTransform::from_to(
            Rect::from_min_size(Pos2::ZERO, response.rect.square_proportions()),
            response.rect,
        );
        let from_screen = to_screen.inverse();

        if self.lines.is_empty() {
            self.lines.push(Line {
                points: vec![],
                stroke: self.stroke,
            });
        }

        let current_line = self.lines.last_mut().unwrap();

        if let Some(pointer_pos) = response.interact_pointer_pos() {
            let canvas_pos = from_screen * pointer_pos;
            if current_line.points.last() != Some(&canvas_pos) {
                current_line.points.push(canvas_pos);
                current_line.stroke = self.stroke;

                response.mark_changed();
            }
        } else if !current_line.points.is_empty() {
            self.lines.push(Line {
                points: vec![],
                stroke: self.stroke,
            });

            response.mark_changed();
        }

        let shapes = self
            .lines
            .iter()
            .filter(|line| line.points.len() >= 2)
            .map(|line| {
                let points: Vec<Pos2> = line.points.iter().map(|p| to_screen * *p).collect();
                egui::Shape::line(smooth_points(points), line.stroke)
            });

        painter.extend(shapes);

        response
    }
}
