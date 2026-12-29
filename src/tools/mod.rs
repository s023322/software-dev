use std::collections::HashMap;

use crate::{canvas::state::CanvasState, icons::Icon};
use egui::emath::RectTransform;
use egui::{CursorIcon, Key, Modifiers, Painter, PointerButton, Pos2, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToolId {
    Draw,
    Erase,
    Select,
    Shape(ShapeKind),
    PanZoom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShapeKind {
    Rect,
    Ellipse,
    Line,
    Arrow,
}

pub trait Tool: Send + Sync {
    fn id(&self) -> ToolId;
    fn name(&self) -> &'static str;
    fn icon(&self) -> Icon;
    fn shortcut(&self) -> Option<(Key, Modifiers)> {
        None
    }
    fn cursor(&self) -> CursorIcon {
        CursorIcon::Default
    }

    fn on_activate(&mut self, _state: &mut CanvasState) {}
    fn on_deactivate(&mut self, _state: &mut CanvasState) {}

    fn on_pointer_down(
        &mut self,
        _state: &mut CanvasState,
        _pos: Pos2,
        _button: PointerButton,
    ) -> bool {
        false
    }
    fn on_pointer_move(&mut self, _state: &mut CanvasState, _pos: Pos2) -> bool {
        false
    }
    fn on_pointer_up(
        &mut self,
        _state: &mut CanvasState,
        _pos: Pos2,
        _button: PointerButton,
    ) -> bool {
        false
    }
    fn on_key_down(&mut self, _state: &mut CanvasState, _key: Key, _mods: Modifiers) -> bool {
        false
    }

    fn ui_options(&mut self, _ui: &mut Ui, _state: &mut CanvasState) {}

    fn paint_overlay(&self, _painter: &Painter, _state: &CanvasState, _to_screen: RectTransform) {}
}

pub struct ToolManager {
    tools: HashMap<ToolId, Box<dyn Tool>>,
    active: ToolId,
    order: Vec<ToolId>,
}

impl Default for ToolManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ToolManager {
    pub fn new() -> Self {
        let mut m = Self {
            tools: HashMap::new(),
            active: ToolId::Draw,
            order: Vec::new(),
        };
        m.register(PanZoomTool::new());
        m.register(DrawTool::new());
        m.register(EraseTool::new());
        m.register(SelectTool::new());
        m.register(ShapeTool::new(ShapeKind::Rect));
        m.register(ShapeTool::new(ShapeKind::Ellipse));
        m.register(ShapeTool::new(ShapeKind::Line));
        m.register(ShapeTool::new(ShapeKind::Arrow));
        m
    }

    fn register(&mut self, tool: impl Tool + 'static) {
        let id = tool.id();
        self.tools.insert(id, Box::new(tool));
        self.order.push(id);
    }

    pub fn set_tool(&mut self, id: ToolId, state: &mut CanvasState) {
        if self.tools.contains_key(&id) {
            if let Some(old) = self.tools.get_mut(&self.active) {
                old.on_deactivate(state);
            }
            self.active = id;
            if let Some(new) = self.tools.get_mut(&id) {
                new.on_activate(state);
            }
        }
    }

    pub fn active_id(&self) -> ToolId {
        self.active
    }

    pub fn active_tool(&mut self) -> &mut dyn Tool {
        self.tools
            .get_mut(&self.active)
            .expect("active tool missing")
            .as_mut()
    }

    pub fn tool(&self, id: ToolId) -> Option<&dyn Tool> {
        self.tools.get(&id).map(|t| t.as_ref())
    }

    pub fn tool_info(&self, id: ToolId) -> Option<(Icon, &'static str)> {
        self.tools.get(&id).map(|t| (t.icon(), t.name()))
    }

    pub fn iter_tools(&self) -> impl Iterator<Item = (&ToolId, &dyn Tool)> {
        self.order
            .iter()
            .filter_map(|id| self.tools.get(id).map(|t| (id, t.as_ref())))
    }

    pub fn on_pointer_down(
        &mut self,
        state: &mut CanvasState,
        pos: Pos2,
        button: PointerButton,
    ) -> bool {
        self.active_tool().on_pointer_down(state, pos, button)
    }

    pub fn on_pointer_move(&mut self, state: &mut CanvasState, pos: Pos2) -> bool {
        self.active_tool().on_pointer_move(state, pos)
    }

    pub fn on_pointer_up(
        &mut self,
        state: &mut CanvasState,
        pos: Pos2,
        button: PointerButton,
    ) -> bool {
        self.active_tool().on_pointer_up(state, pos, button)
    }

    pub fn on_key_down(&mut self, state: &mut CanvasState, key: Key, mods: Modifiers) -> bool {
        self.active_tool().on_key_down(state, key, mods)
    }
}

pub mod draw;
pub mod erase;
pub mod pan_zoom;
pub mod select;
pub mod shape;

pub use draw::DrawTool;
pub use erase::EraseTool;
pub use pan_zoom::PanZoomTool;
pub use select::SelectTool;
pub use shape::ShapeTool;
