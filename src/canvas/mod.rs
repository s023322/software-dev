mod renderer;
pub mod state;

use egui::{
    Button, Frame, Key, Margin, Panel, PointerButton, Response, Sense, Ui, ViewportCommand, vec2,
};
use renderer::paint;
pub use state::{CanvasState, Line, Selection};

use crate::{icons::Icon, tools::ToolManager};

#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Canvas {
    state: CanvasState,
    tool_manager: ToolManager,
}

impl Default for Canvas {
    fn default() -> Self {
        Self::new(CanvasState::default())
    }
}

impl Canvas {
    pub fn new(state: CanvasState) -> Self {
        Self {
            state,
            tool_manager: ToolManager::new(),
        }
    }

    pub fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        ctx.input_mut(|i| {
            // Update modifiers for tools that need it
            self.state.modifiers = i.modifiers;

            // Global shortcuts
            if i.key_pressed(Key::Z) && i.modifiers.command {
                if i.modifiers.shift {
                    self.state.redo();
                } else {
                    self.state.undo();
                }
            } else if i.key_pressed(Key::Y) && !i.modifiers.shift {
                self.state.redo();
            } else if i.key_pressed(Key::Delete) || i.key_pressed(Key::Backspace) {
                // Let active tool handle delete
                let key = if i.key_pressed(Key::Delete) {
                    Key::Delete
                } else {
                    Key::Backspace
                };
                self.tool_manager
                    .on_key_down(&mut self.state, key, i.modifiers);
            } else if i.key_pressed(Key::Escape) {
                self.state.selection = None;
            } else {
                // Delegate to active tool for any other pressed keys
                for key in i.keys_down.iter() {
                    self.tool_manager
                        .on_key_down(&mut self.state, *key, i.modifiers);
                }
            }
        });
    }

    pub fn ui_sidebar(&mut self, ui: &mut Ui) -> Response {
        // Collect tool IDs first to avoid borrow issues
        let tool_ids: Vec<_> = self.tool_manager.iter_tools().map(|(id, _)| *id).collect();
        let active_id = self.tool_manager.active_id();

        Panel::left("tools")
            .exact_size(56.0)
            .resizable(false)
            .frame(
                Frame::default()
                    .inner_margin(Margin::same(8))
                    .fill(ui.style().visuals.panel_fill),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);

                // Tool buttons
                for id in tool_ids {
                    if let Some((icon, name)) = self.tool_manager.tool_info(id) {
                        let selected = id == active_id;
                        let response = ui.add_sized(
                            [40.0, 40.0],
                            Button::image(icon.img())
                                .image_tint_follows_text_color(true)
                                .selected(selected),
                        );
                        if response.clicked() {
                            self.tool_manager.set_tool(id, &mut self.state);
                        }
                        response.on_hover_text(name);
                    }
                }

                ui.separator();

                // Undo/Redo
                ui.spacing_mut().button_padding = vec2(8.0, 4.0);
                if ui
                    .add_enabled(
                        self.state.can_undo(),
                        Button::image(Icon::Undo.img()).image_tint_follows_text_color(true),
                    )
                    .on_hover_text("Undo (Ctrl+Z)")
                    .clicked()
                {
                    self.state.undo();
                }
                if ui
                    .add_enabled(
                        self.state.can_redo(),
                        Button::image(Icon::Redo.img()).image_tint_follows_text_color(true),
                    )
                    .on_hover_text("Redo (Ctrl+Y)")
                    .clicked()
                {
                    self.state.redo();
                }

                ui.separator();

                // Clear button
                if ui
                    .add_enabled(self.state.can_undo(), Button::new("Clear"))
                    .clicked()
                {
                    self.state.clear();
                }

                // Active tool options
                ui.separator();
                self.tool_manager
                    .active_tool()
                    .ui_options(ui, &mut self.state);
            })
            .response
    }

    pub fn ui_content(&mut self, ui: &mut Ui) -> Response {
        let (mut response, painter) =
            ui.allocate_painter(ui.available_size_before_wrap(), Sense::drag());

        // Viewport transform with pan/zoom
        let to_screen = renderer::viewport_transform(
            response.rect,
            self.state.viewport_offset,
            self.state.zoom,
        );
        let from_screen = to_screen.inverse();

        // Update cursor
        let cursor = self.tool_manager.active_tool().cursor();
        response.ctx.set_cursor_icon(cursor);

        // Handle pointer input
        if let Some(pointer_pos) = response.interact_pointer_pos() {
            let canvas_pos = from_screen * pointer_pos;

            // Get pressed button
            let button = response.ctx.input(|i| {
                if i.pointer.primary_down() {
                    Some(PointerButton::Primary)
                } else if i.pointer.secondary_down() {
                    Some(PointerButton::Secondary)
                } else if i.pointer.middle_down() {
                    Some(PointerButton::Middle)
                } else {
                    None
                }
            });

            if response.drag_started() {
                if let Some(btn) = button {
                    self.tool_manager
                        .on_pointer_down(&mut self.state, canvas_pos, btn);
                }
            } else if response.dragged() {
                self.tool_manager
                    .on_pointer_move(&mut self.state, canvas_pos);
            } else if response.drag_stopped() {
                let released = response.ctx.input(|i| {
                    if i.pointer.primary_released() {
                        Some(PointerButton::Primary)
                    } else if i.pointer.secondary_released() {
                        Some(PointerButton::Secondary)
                    } else if i.pointer.any_released() {
                        Some(PointerButton::Middle)
                    } else {
                        None
                    }
                });
                if let Some(btn) = released {
                    self.tool_manager
                        .on_pointer_up(&mut self.state, canvas_pos, btn);
                }
            }
        }

        // Handle scroll for zoom (when not panning)
        if response.hovered() && !response.dragged() {
            let scroll = response.ctx.input(|i| i.smooth_scroll_delta.y);
            if scroll != 0.0 && self.state.modifiers.command {
                let zoom_factor = 1.0 + scroll * 0.01;
                self.state.zoom = (self.state.zoom * zoom_factor).clamp(0.1, 10.0);
                response.mark_changed();
            }
        }

        if response.changed() {
            response.mark_changed();
        }

        // Paint canvas content
        paint(&painter, &self.state, &to_screen);

        // Paint tool overlay
        self.tool_manager
            .active_tool()
            .paint_overlay(&painter, &self.state, to_screen);

        response
    }

    pub fn ui_menu(&mut self, ui: &mut Ui) -> Response {
        ui.scope(|ui| {
            ui.menu_button("File", |ui| {
                ui.spacing_mut().button_padding = vec2(8.0, 4.0);
                if ui.button("Quit").clicked() {
                    ui.send_viewport_cmd(ViewportCommand::Close);
                }
            });
            ui.menu_button("Edit", |ui| {
                ui.spacing_mut().button_padding = vec2(8.0, 4.0);
                if ui
                    .add_enabled(self.state.can_undo(), Button::new("Undo"))
                    .clicked()
                {
                    self.state.undo();
                }
                if ui
                    .add_enabled(self.state.can_redo(), Button::new("Redo"))
                    .clicked()
                {
                    self.state.redo();
                }
                if ui
                    .add_enabled(self.state.can_undo(), Button::new("Clear"))
                    .clicked()
                {
                    self.state.clear();
                }
            });
            ui.menu_button("Tools", |ui| {
                ui.spacing_mut().button_padding = vec2(8.0, 4.0);
                let tool_ids: Vec<_> = self.tool_manager.iter_tools().map(|(id, _)| *id).collect();
                let active_id = self.tool_manager.active_id();
                for id in tool_ids {
                    if let Some((_, name)) = self.tool_manager.tool_info(id) {
                        let selected = id == active_id;
                        if ui.selectable_label(selected, name).clicked() {
                            self.tool_manager.set_tool(id, &mut self.state);
                        }
                    }
                }
            });
            ui.menu_button("View", |ui| {
                ui.spacing_mut().button_padding = vec2(8.0, 4.0);
                if ui.button("Reset View").clicked() {
                    self.state.viewport_offset = egui::Vec2::ZERO;
                    self.state.zoom = 1.0;
                }
                ui.add(egui::Slider::new(&mut self.state.zoom, 0.1..=10.0).text("Zoom"));
            });
        })
        .response
    }
}
