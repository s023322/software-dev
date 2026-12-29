use egui::{Image, include_image};

pub enum Icon {
    Pencil,
    Eraser,
    Undo,
    Redo,
    Select,
    Rectangle,
    Ellipse,
    Line,
    Arrow,
    Pan,
}

impl Icon {
    pub fn img(&self) -> Image<'static> {
        match self {
            Self::Pencil => Image::new(include_image!("../assets/icons/pencil.svg")),
            Self::Eraser => Image::new(include_image!("../assets/icons/eraser.svg")),
            Self::Undo => Image::new(include_image!("../assets/icons/undo.svg")),
            Self::Redo => Image::new(include_image!("../assets/icons/redo.svg")),
            Self::Select => Image::new(include_image!("../assets/icons/square-dashed.svg")),
            Self::Rectangle => Image::new(include_image!("../assets/icons/square.svg")),
            Self::Ellipse => Image::new(include_image!("../assets/icons/circle.svg")),
            Self::Line => Image::new(include_image!("../assets/icons/minus.svg")),
            Self::Arrow => Image::new(include_image!("../assets/icons/arrow.svg")),
            Self::Pan => Image::new(include_image!("../assets/icons/hand.svg")),
        }
    }
}
