//! 共用样式控件的公开装配与绘制辅助。

use crate::core::component::{Component, ComponentTransform, EventPropagation};
use crate::core::layout_props::LayoutProps;
use crate::core::style_props::{BorderLineStyle, StyleProps, TextDecoration, TextTransform};
use crate::core::theme::{TextAlign, TextBaseline, current_theme};
use crate::core::{Point, Rect, SemanticIcon, UIRenderContext, UiEvent};
use crate::impl_component_layout_props;

mod icon;
mod surface;
mod text;
pub use icon::StyledIcon;
pub use surface::StyledSurface;
pub use text::StyledText;

#[cfg(test)]
#[path = "styled/tests.rs"]
mod tests;

fn border_dash_pattern(style: &StyleProps) -> Option<Vec<f32>> {
    if let Some(dash) = style.border.dash {
        return Some(vec![dash[0], dash[1]]);
    }

    match style.border.line_style {
        Some(BorderLineStyle::Dashed) => Some(vec![6.0, 4.0]),
        Some(BorderLineStyle::Dotted) => Some(vec![1.0, 3.0]),
        _ => None,
    }
}

fn transform_text(text: &str, transform: Option<TextTransform>) -> String {
    match transform.unwrap_or(TextTransform::None) {
        TextTransform::None => text.to_string(),
        TextTransform::Uppercase => text.to_uppercase(),
        TextTransform::Lowercase => text.to_lowercase(),
        TextTransform::Capitalize => text
            .split_whitespace()
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    Some(first) => first
                        .to_uppercase()
                        .chain(chars.flat_map(char::to_lowercase))
                        .collect(),
                    None => String::new(),
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
    }
}

fn draw_text_decoration(
    ctx: &mut UIRenderContext,
    decoration: TextDecoration,
    bounds: Rect,
    padding: crate::core::style_props::EdgeInsets,
    color: [f32; 4],
    font_size: f32,
) {
    if decoration == TextDecoration::None {
        return;
    }

    let x = padding.left;
    let width = (bounds.width - padding.horizontal()).max(0.0);
    if width <= 0.0 {
        return;
    }

    let y = match decoration {
        TextDecoration::Underline => padding.top + font_size + 2.0,
        TextDecoration::LineThrough => padding.top + font_size * 0.55,
        TextDecoration::None => return,
    };
    ctx.draw_line(Point::new(x, y), Point::new(x + width, y), 1.0, color);
}
