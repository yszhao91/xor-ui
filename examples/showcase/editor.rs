//! 产品级 EditorWorkbench 的 Showcase 宿主。

pub(crate) use xor_ui::EditorWorkbench;
use xor_ui::layout::{Dimension, FlexBox, FlexDirection, Padding};
use xor_ui::{editor_theme, set_theme};

pub struct EditorShowcase {
    pub container: FlexBox,
}

impl EditorShowcase {
    pub fn new() -> Self {
        Self {
            container: FlexBox::new(Dimension::Percent(100.0), Dimension::Auto)
                .direction(FlexDirection::Column)
                .gap(0.0)
                .padding(Padding::all(0.0)),
        }
    }

    pub fn for_viewport(width: f32, height: f32) -> Self {
        set_theme(editor_theme());
        let mut showcase = Self::new();
        showcase
            .container
            .add_child(Box::new(EditorWorkbench::new(width, height)));
        showcase
    }
}
