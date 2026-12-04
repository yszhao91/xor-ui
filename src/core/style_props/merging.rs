//! merging：复用原类型和状态，保留原执行顺序。
use super::*;

impl StyleProps {
    pub fn effective_opacity(&self) -> f32 {
        self.opacity.unwrap_or(1.0).clamp(0.0, 1.0)
    }

    pub fn is_displayed(&self) -> bool {
        self.display != Some(Display::None)
    }

    pub fn is_visible(&self) -> bool {
        self.is_displayed()
            && self.visibility.unwrap_or(Visibility::Visible) == Visibility::Visible
            && self.effective_opacity() > 0.0
    }

    pub fn clips_overflow(&self) -> bool {
        let clips = |overflow: Option<Overflow>| {
            matches!(
                overflow.unwrap_or(Overflow::Visible),
                Overflow::Hidden | Overflow::Scroll | Overflow::Auto
            )
        };
        clips(self.overflow_x) || clips(self.overflow_y)
    }

    pub fn apply_opacity(&self, mut color: [f32; 4]) -> [f32; 4] {
        color[3] *= self.effective_opacity();
        color
    }

    pub fn merge(mut self, overrides: Self) -> Self {
        if let Some(width) = overrides.width {
            self.width = Some(width);
        }
        if let Some(height) = overrides.height {
            self.height = Some(height);
        }
        if let Some(min_width) = overrides.min_width {
            self.min_width = Some(min_width);
        }
        if let Some(max_width) = overrides.max_width {
            self.max_width = Some(max_width);
        }
        if let Some(min_height) = overrides.min_height {
            self.min_height = Some(min_height);
        }
        if let Some(max_height) = overrides.max_height {
            self.max_height = Some(max_height);
        }
        if let Some(margin) = overrides.margin {
            self.margin = Some(margin);
        }
        if let Some(padding) = overrides.padding {
            self.padding = Some(padding);
        }
        if let Some(background) = overrides.background {
            self.background = Some(background);
        }
        if let Some(display) = overrides.display {
            self.display = Some(display);
        }
        if let Some(visibility) = overrides.visibility {
            self.visibility = Some(visibility);
        }
        if let Some(opacity) = overrides.opacity {
            self.opacity = Some(opacity);
        }
        if let Some(overflow_x) = overrides.overflow_x {
            self.overflow_x = Some(overflow_x);
        }
        if let Some(overflow_y) = overrides.overflow_y {
            self.overflow_y = Some(overflow_y);
        }
        if let Some(box_sizing) = overrides.box_sizing {
            self.box_sizing = Some(box_sizing);
        }
        if let Some(z_index) = overrides.z_index {
            self.z_index = Some(z_index);
        }
        if let Some(border_color) = overrides.border.color {
            self.border.color = Some(border_color);
        }
        if let Some(border_width) = overrides.border.width {
            self.border.width = Some(border_width);
        }
        if let Some(border_radius) = overrides.border.radius {
            self.border.radius = Some(border_radius);
        }
        if let Some(border_dash) = overrides.border.dash {
            self.border.dash = Some(border_dash);
        }
        if let Some(border_line_style) = overrides.border.line_style {
            self.border.line_style = Some(border_line_style);
        }
        if let Some(text_color) = overrides.text.color {
            self.text.color = Some(text_color);
        }
        if let Some(placeholder_color) = overrides.text.placeholder_color {
            self.text.placeholder_color = Some(placeholder_color);
        }
        if let Some(affix_color) = overrides.text.affix_color {
            self.text.affix_color = Some(affix_color);
        }
        if let Some(font_size) = overrides.text.font_size {
            self.text.font_size = Some(font_size);
        }
        if let Some(line_height) = overrides.text.line_height {
            self.text.line_height = Some(line_height);
        }
        if let Some(font_weight) = overrides.text.font_weight {
            self.text.font_weight = Some(font_weight);
        }
        if let Some(font_family) = overrides.text.font_family {
            self.text.font_family = Some(font_family);
        }
        if let Some(letter_spacing) = overrides.text.letter_spacing {
            self.text.letter_spacing = Some(letter_spacing);
        }
        if let Some(text_align) = overrides.text.text_align {
            self.text.text_align = Some(text_align);
        }
        if let Some(text_decoration) = overrides.text.text_decoration {
            self.text.text_decoration = Some(text_decoration);
        }
        if let Some(text_transform) = overrides.text.text_transform {
            self.text.text_transform = Some(text_transform);
        }
        self
    }
}
