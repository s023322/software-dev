use super::state::CanvasState;
use egui::{Painter, Pos2, Rect, emath};

pub fn smooth_points(pts: &[Pos2]) -> Vec<Pos2> {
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
        #[expect(clippy::cast_possible_truncation)]
        let steps = (screen_len / 6.0).round().clamp(2.0, 12.0) as usize;

        for i in 0..steps {
            let t = i as f32 / steps as f32;
            let u = 1.0 - t;
            let x = u * u * m1.x + 2.0 * u * t * p1.x + t * t * m2.x;
            let y = u * u * m1.y + 2.0 * u * t * p1.y + t * t * m2.y;
            out.push(egui::pos2(x, y));
        }
    }

    out.push(*pts.last().expect("failed to get point"));
    out
}

pub fn viewport_transform(rect: Rect) -> emath::RectTransform {
    emath::RectTransform::from_to(
        Rect::from_min_size(Pos2::ZERO, rect.square_proportions()),
        rect,
    )
}

pub fn paint(painter: &Painter, state: &CanvasState) {
    let to_screen = viewport_transform(painter.clip_rect());

    let shapes = state
        .lines
        .iter()
        .filter(|line| line.points.len() >= 2)
        .map(|line| {
            let points: Vec<Pos2> = line.points.iter().map(|p| to_screen * *p).collect();
            egui::Shape::line(smooth_points(&points), line.stroke)
        });

    painter.extend(shapes);
}
