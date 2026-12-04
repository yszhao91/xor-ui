//! text：复用原类型和状态，保留原执行顺序。
use super::*;

impl StyleProps {
    pub fn color(mut self, color: [f32; 4]) -> Self {
        self.text.color = Some(color);
        self
    }

    pub fn placeholder_color(mut self, color: [f32; 4]) -> Self {
        self.text.placeholder_color = Some(color);
        self
    }

    pub fn affix_color(mut self, color: [f32; 4]) -> Self {
        self.text.affix_color = Some(color);
        self
    }

    pub fn font_size(mut self, size: f32) -> Self {
        self.text.font_size = Some(size);
        self
    }

    pub fn line_height(mut self, line_height: f32) -> Self {
        self.text.line_height = Some(line_height);
        self
    }

    pub fn font_weight(mut self, weight: FontWeight) -> Self {
        self.text.font_weight = Some(weight);
        self
    }

    pub fn font_family(mut self, family: CssFontFamily) -> Self {
        self.text.font_family = Some(family);
        self
    }

    pub fn letter_spacing(mut self, spacing: f32) -> Self {
        self.text.letter_spacing = Some(spacing);
        self
    }

    pub fn text_align(mut self, align: TextAlign) -> Self {
        self.text.text_align = Some(align);
        self
    }

    pub fn text_decoration(mut self, decoration: TextDecoration) -> Self {
        self.text.text_decoration = Some(decoration);
        self
    }

    pub fn text_transform(mut self, transform: TextTransform) -> Self {
        self.text.text_transform = Some(transform);
        self
    }
}
