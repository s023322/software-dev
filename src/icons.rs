use egui::{Image, ImageSource, include_image};

pub enum Icon {
    Pencil,
    Undo,
    Redo,
    Clear,
}

impl Icon {
    fn source(&self) -> ImageSource<'static> {
        match self {
            Self::Pencil => include_image!("../assets/icons/pencil.svg"),
            Self::Undo => include_image!("../assets/icons/undo.svg"),
            Self::Redo => include_image!("../assets/icons/redo.svg"),
            Self::Clear => include_image!("../assets/icons/trash-close.svg"),
        }
    }

    pub fn img(&self) -> Image<'static> {
        Image::new(self.source())
    }
}
