//! CSS-like StyleProps showcase.

use super::layout_helpers::*;
use xor_ui::core::component::Component;
use xor_ui::core::theme::{FontWeight, TextAlign};
use xor_ui::core::{
    BorderLineStyle, ComponentTransform, Display, LayoutProps, Overflow, Rect, StyleProps,
    TextDecoration, TextTransform, UIRenderContext, Visibility,
};
use xor_ui::general::{StyledSurface, StyledText};
use xor_ui::layout::{AlignItems, Dimension, FlexDirection, FlexWrap, HBox, VBox};

const STYLE_CARD_BG: [f32; 4] = [0.11, 0.13, 0.18, 1.0];
const STYLE_ACCENT: [f32; 4] = [0.26, 0.58, 0.96, 1.0];
const STYLE_ACCENT_SOFT: [f32; 4] = [0.26, 0.58, 0.96, 0.16];
const STYLE_TEXT: [f32; 4] = [0.95, 0.97, 1.0, 1.0];
const STYLE_MUTED: [f32; 4] = [0.62, 0.68, 0.76, 1.0];

pub struct StyleShowcase {
    pub container: VBox,
}

impl StyleShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Style",
            "CSS-like StyleProps is the shared styling contract for surfaces, text, icons, and editor controls.",
        );

        let mut surface_section = create_example_section(
            "Box model",
            "Width, height, padding, background, opacity, border radius, border color, and border style all flow through StyleProps.",
        );
        let mut surface_row = Self::row();
        surface_row.add_child(Box::new(StyleTokenCard::new(
            "Surface",
            StyleProps::new()
                .size(178.0, 84.0)
                .padding_vh(10.0, 12.0)
                .background(STYLE_CARD_BG)
                .border_color(STYLE_ACCENT)
                .border_width(1.0)
                .border_radius(6.0)
                .color(STYLE_TEXT)
                .font_size(13.0)
                .font_weight(FontWeight::Semibold),
        )));
        surface_row.add_child(Box::new(StyleTokenCard::new(
            "Dashed",
            StyleProps::new()
                .size(178.0, 84.0)
                .padding_vh(10.0, 12.0)
                .background(STYLE_ACCENT_SOFT)
                .border_color(STYLE_ACCENT)
                .border_width(1.0)
                .border_radius(6.0)
                .border_line_style(BorderLineStyle::Dashed)
                .color([0.04, 0.16, 0.34, 1.0])
                .font_size(13.0),
        )));
        surface_row.add_child(Box::new(StyleTokenCard::new(
            "Opacity",
            StyleProps::new()
                .size(178.0, 84.0)
                .padding_vh(10.0, 12.0)
                .background([0.24, 0.50, 0.42, 1.0])
                .opacity(0.68)
                .border_color([0.13, 0.30, 0.26, 1.0])
                .border_width(1.0)
                .border_radius(6.0)
                .color(STYLE_TEXT)
                .font_size(13.0),
        )));
        surface_row.layout_children();
        surface_section.add_child(Box::new(surface_row));
        surface_section.layout_children();
        container.add_child(Box::new(surface_section));

        let mut text_section = create_example_section(
            "Text",
            "Text color, size, weight, alignment, transform, decoration, and line height stay in the same StyleProps object.",
        );
        let mut text_column = create_vertical_example_container();
        text_column.add_child(Box::new(
            StyledText::new("centered uppercase label").style(
                StyleProps::new()
                    .size(360.0, 30.0)
                    .padding_vh(6.0, 10.0)
                    .background([0.97, 0.98, 1.0, 1.0])
                    .border_color(ShowcasePalette::BORDER)
                    .border_width(1.0)
                    .border_radius(4.0)
                    .color([0.06, 0.19, 0.38, 1.0])
                    .font_size(13.0)
                    .font_weight(FontWeight::Semibold)
                    .text_align(TextAlign::Center)
                    .text_transform(TextTransform::Uppercase)
                    .text_decoration(TextDecoration::Underline),
            ),
        ));
        text_column.add_child(Box::new(
            StyledText::new("right aligned status text").style(
                StyleProps::new()
                    .size(360.0, 28.0)
                    .padding_vh(5.0, 10.0)
                    .background([1.0, 1.0, 1.0, 1.0])
                    .border_color(ShowcasePalette::BORDER_SUBTLE)
                    .border_width(1.0)
                    .border_radius(4.0)
                    .color([0.32, 0.38, 0.48, 1.0])
                    .font_size(12.0)
                    .text_align(TextAlign::Right)
                    .text_decoration(TextDecoration::LineThrough),
            ),
        ));
        text_column.layout_children();
        text_section.add_child(Box::new(text_column));
        text_section.layout_children();
        container.add_child(Box::new(text_section));

        let mut behavior_section = create_example_section(
            "Visibility and overflow",
            "Display, visibility, overflow clipping, and margin/padding helpers are part of the same style system.",
        );
        let mut behavior_row = Self::row();
        behavior_row.add_child(Box::new(StyleTokenCard::new(
            "Clipped",
            StyleProps::new()
                .size(178.0, 70.0)
                .padding(8.0)
                .background([0.98, 0.99, 1.0, 1.0])
                .border_color(ShowcasePalette::BORDER)
                .border_width(1.0)
                .border_radius(6.0)
                .overflow(Overflow::Hidden)
                .color([0.10, 0.16, 0.24, 1.0])
                .font_size(12.0),
        )));
        behavior_row.add_child(Box::new(StyleTokenCard::new(
            "Hidden",
            StyleProps::new()
                .size(178.0, 70.0)
                .padding(8.0)
                .background([0.95, 0.96, 0.98, 1.0])
                .border_color(ShowcasePalette::BORDER)
                .border_width(1.0)
                .border_radius(6.0)
                .visibility(Visibility::Hidden)
                .color(STYLE_MUTED)
                .font_size(12.0),
        )));
        behavior_row.add_child(Box::new(StyleTokenCard::new(
            "Display none",
            StyleProps::new()
                .size(178.0, 70.0)
                .padding(8.0)
                .background([0.95, 0.96, 0.98, 1.0])
                .border_color(ShowcasePalette::BORDER)
                .border_width(1.0)
                .border_radius(6.0)
                .display(Display::None)
                .color(STYLE_MUTED)
                .font_size(12.0),
        )));
        behavior_row.layout_children();
        behavior_section.add_child(Box::new(behavior_row));
        behavior_section.layout_children();
        container.add_child(Box::new(behavior_section));

        container.layout_children();
        Self { container }
    }

    fn row() -> HBox {
        HBox::new(Dimension::Percent(100.0), Dimension::Auto)
            .direction(FlexDirection::Row)
            .gap(ShowcaseSpacing::STANDARD)
            .flex_wrap(FlexWrap::Wrap)
            .align_items(AlignItems::Center)
    }
}

struct StyleTokenCard {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    label: String,
    style: StyleProps,
}

impl StyleTokenCard {
    fn new(label: impl Into<String>, style: StyleProps) -> Self {
        Self {
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            label: label.into(),
            style,
        }
    }
}

impl Component for StyleTokenCard {
    xor_ui::impl_component_layout_props!();

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(
            0.0,
            0.0,
            self.style.width.unwrap_or(178.0),
            self.style.height.unwrap_or(84.0),
        )
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let bounds = self.local_bounds();
        let mut surface = StyledSurface::from_rect(bounds).style(self.style);
        Component::render(&mut surface, ctx);

        if !self.style.is_visible() {
            return;
        }

        let padding = self.style.padding.unwrap_or_default();
        let label_style = StyleProps::new()
            .size((bounds.width - padding.horizontal()).max(0.0), 18.0)
            .color(self.style.text.color.unwrap_or(STYLE_TEXT))
            .font_size(self.style.text.font_size.unwrap_or(13.0))
            .font_weight(self.style.text.font_weight.unwrap_or(FontWeight::Normal))
            .text_align(self.style.text.text_align.unwrap_or(TextAlign::Left));
        let mut label = StyledText::new(&self.label)
            .position(padding.left, padding.top)
            .style(label_style);
        Component::render(&mut label, ctx);

        let meta_style = StyleProps::new()
            .size((bounds.width - padding.horizontal()).max(0.0), 18.0)
            .color(STYLE_MUTED)
            .font_size(11.0);
        let mut meta = StyledText::new("StyleProps")
            .position(padding.left, bounds.height - padding.bottom - 18.0)
            .style(meta_style);
        Component::render(&mut meta, ctx);
    }
}

#[cfg(test)]
mod tests;
