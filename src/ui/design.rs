use egui::{Color32, Context, CornerRadius, Margin, Shadow, Stroke, Vec2};

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub fg: Color32,
    pub card: Color32,
    pub card_fg: Color32,
    pub popover: Color32,
    pub popover_fg: Color32,
    pub primary: Color32,
    pub primary_fg: Color32,
    pub secondary: Color32,
    pub secondary_fg: Color32,
    pub muted: Color32,
    pub muted_fg: Color32,
    pub accent: Color32,
    pub accent_fg: Color32,
    pub destructive: Color32,
    pub border: Color32,
    pub input: Color32,
    pub dark: bool,
    pub radius: u8,
}

impl Palette {
    pub fn from_theme(dark: bool) -> Self {
        if dark {
            Self {
                bg: Color32::from_rgb(14, 14, 16),
                fg: Color32::from_rgb(245, 245, 247),
                card: Color32::from_rgb(28, 28, 30),
                card_fg: Color32::from_rgb(245, 245, 247),
                popover: Color32::from_rgb(36, 36, 40),
                popover_fg: Color32::from_rgb(245, 245, 247),
                primary: Color32::from_rgb(10, 132, 255),
                primary_fg: Color32::WHITE,
                secondary: Color32::from_rgb(44, 44, 48),
                secondary_fg: Color32::from_rgb(235, 235, 240),
                muted: Color32::from_rgb(34, 34, 38),
                muted_fg: Color32::from_rgb(152, 152, 157),
                accent: Color32::from_rgb(58, 58, 64),
                accent_fg: Color32::WHITE,
                destructive: Color32::from_rgb(255, 69, 58),
                border: Color32::from_rgb(62, 62, 68),
                input: Color32::from_rgb(38, 38, 42),
                dark: true,
                radius: 10,
            }
        } else {
            Self {
                bg: Color32::from_rgb(242, 242, 247),
                fg: Color32::from_rgb(28, 28, 30),
                card: Color32::from_rgb(255, 255, 255),
                card_fg: Color32::from_rgb(28, 28, 30),
                popover: Color32::from_rgb(255, 255, 255),
                popover_fg: Color32::from_rgb(28, 28, 30),
                primary: Color32::from_rgb(0, 122, 255),
                primary_fg: Color32::WHITE,
                secondary: Color32::from_rgb(229, 229, 234),
                secondary_fg: Color32::from_rgb(28, 28, 30),
                muted: Color32::from_rgb(235, 235, 240),
                muted_fg: Color32::from_rgb(110, 110, 115),
                accent: Color32::from_rgb(216, 216, 222),
                accent_fg: Color32::from_rgb(28, 28, 30),
                destructive: Color32::from_rgb(255, 59, 48),
                border: Color32::from_rgb(209, 209, 214),
                input: Color32::from_rgb(255, 255, 255),
                dark: false,
                radius: 10,
            }
        }
    }
}

pub fn apply_design(ctx: &Context, p: Palette) {
    ctx.global_style_mut(|style| {
        let v = &mut style.visuals;

        let r_control = CornerRadius::same(p.radius);
        let r_overlay = CornerRadius::same(p.radius.saturating_add(4));

        style.spacing.button_padding = Vec2::new(7.0, 7.0);
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);

        v.dark_mode = p.dark;
        v.window_fill = p.bg;
        v.panel_fill = p.card;
        v.extreme_bg_color = p.input;
        v.window_corner_radius = r_overlay;
        v.menu_corner_radius = r_overlay;

        // Shadow for menus and popovers
        v.popup_shadow = Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: if p.dark {
                Color32::from_black_alpha(110)
            } else {
                Color32::from_black_alpha(28)
            },
        };

        // Static / non-interactive
        v.widgets.noninteractive.corner_radius = r_control;
        v.widgets.noninteractive.bg_fill = p.card;
        v.widgets.noninteractive.bg_stroke = Stroke::new(0.5, p.border);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.muted_fg);

        // Default / secondary buttons
        v.widgets.inactive.corner_radius = r_control;
        v.widgets.inactive.weak_bg_fill = p.secondary;
        v.widgets.inactive.bg_fill = p.secondary;
        v.widgets.inactive.bg_stroke = Stroke::new(0.5, p.border);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.secondary_fg);

        // Hover state
        v.widgets.hovered.corner_radius = r_control;
        v.widgets.hovered.weak_bg_fill = p.accent;
        v.widgets.hovered.bg_fill = p.accent;
        v.widgets.hovered.bg_stroke = Stroke::new(0.5, p.border);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, p.accent_fg);

        // Pressed / active state
        v.widgets.active.corner_radius = r_control;
        v.widgets.active.bg_fill = p.primary;
        v.widgets.active.weak_bg_fill = p.primary;
        v.widgets.active.bg_stroke = Stroke::NONE;
        v.widgets.active.fg_stroke = Stroke::new(1.0, p.primary_fg);

        // Open menus / popups
        v.widgets.open.corner_radius = r_overlay;
        v.widgets.open.bg_fill = p.popover;
        v.widgets.open.weak_bg_fill = p.popover;
        v.widgets.open.bg_stroke = Stroke::new(0.5, p.border);
        v.widgets.open.fg_stroke = Stroke::new(1.0, p.popover_fg);

        v.selection.bg_fill = p.primary.linear_multiply(0.22);
        v.selection.stroke = Stroke::new(1.0, p.primary);
    });
}

pub fn card_frame(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(0.5, p.border))
        .corner_radius(CornerRadius::same(p.radius.saturating_add(2)))
        .inner_margin(Margin::same(12))
}
