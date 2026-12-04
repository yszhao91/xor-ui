//! Shared layout helpers for component showcase pages.

use xor_ui::TypographyText as Text;
use xor_ui::core::component::Component;
use xor_ui::layout::{Border, Dimension, FlexDirection, FlexWrap, HBox, Padding, VBox};

/// Canonical visual tokens for every page in the review Showcase.
pub struct ShowcasePalette;

impl ShowcasePalette {
    pub const HEADING: [f32; 4] = [0.07, 0.10, 0.16, 1.0];
    pub const TEXT: [f32; 4] = [0.13, 0.17, 0.23, 1.0];
    pub const TEXT_SECONDARY: [f32; 4] = [0.27, 0.32, 0.40, 1.0];
    pub const TEXT_MUTED: [f32; 4] = [0.39, 0.44, 0.52, 1.0];
    pub const SURFACE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
    pub const SURFACE_SUBTLE: [f32; 4] = [0.95, 0.97, 1.0, 1.0];
    pub const BORDER: [f32; 4] = [0.79, 0.84, 0.90, 1.0];
    pub const BORDER_SUBTLE: [f32; 4] = [0.84, 0.89, 0.96, 1.0];
}

pub struct ShowcaseTypography;

impl ShowcaseTypography {
    pub const PAGE_TITLE: f32 = 28.0;
    pub const SUBSECTION_TITLE: f32 = 16.0;
    pub const BODY: f32 = 14.0;
}

pub struct ShowcaseSpacing;

impl ShowcaseSpacing {
    pub const LARGE: f32 = 40.0;
    pub const MEDIUM: f32 = 24.0;
    pub const STANDARD: f32 = 16.0;
    pub const SMALL: f32 = 8.0;
}

pub struct ShowcaseRadii;

impl ShowcaseRadii {
    pub const HEADER: f32 = 12.0;
    pub const SECTION: f32 = 10.0;
    pub const TRAY: f32 = 8.0;
}

pub fn create_showcase_page(title: &str, description: &str) -> VBox {
    let mut page = VBox::new(Dimension::Percent(100.0), Dimension::Auto)
        .direction(FlexDirection::Column)
        .gap(ShowcaseSpacing::MEDIUM);
    let mut header = VBox::new(Dimension::Percent(100.0), Dimension::Auto)
        .direction(FlexDirection::Column)
        .gap(ShowcaseSpacing::SMALL)
        .padding(Padding::all(ShowcaseSpacing::MEDIUM))
        .background(ShowcasePalette::SURFACE_SUBTLE)
        .border(Border {
            width: 1.0,
            radius: ShowcaseRadii::HEADER,
            color: ShowcasePalette::BORDER_SUBTLE,
        });
    header.add_child(Box::new(
        Text::new(title)
            .font_size(ShowcaseTypography::PAGE_TITLE)
            .with_color(ShowcasePalette::HEADING),
    ));
    header.add_child(Box::new(
        Text::new(description)
            .font_size(ShowcaseTypography::BODY)
            .with_color(ShowcasePalette::TEXT_SECONDARY),
    ));
    page.add_child(Box::new(header));
    page
}

pub fn create_example_section(title: &str, description: &str) -> VBox {
    let mut section = VBox::new(Dimension::Percent(100.0), Dimension::Auto)
        .direction(FlexDirection::Column)
        .gap(ShowcaseSpacing::STANDARD)
        .padding(Padding::all(ShowcaseSpacing::MEDIUM))
        .background(ShowcasePalette::SURFACE)
        .border(Border {
            width: 1.0,
            radius: ShowcaseRadii::SECTION,
            color: ShowcasePalette::BORDER,
        });

    section.add_child(Box::new(
        Text::new(title)
            .font_size(ShowcaseTypography::SUBSECTION_TITLE)
            .with_color(ShowcasePalette::TEXT),
    ));

    if !description.is_empty() {
        section.add_child(Box::new(
            Text::new(description)
                .font_size(ShowcaseTypography::BODY)
                .with_color(ShowcasePalette::TEXT_MUTED),
        ));
    }

    section
}

pub fn create_horizontal_example_container() -> HBox {
    HBox::new(Dimension::Percent(100.0), Dimension::Auto)
        .direction(FlexDirection::Row)
        .gap(ShowcaseSpacing::STANDARD)
        .flex_wrap(FlexWrap::Wrap)
        .padding(Padding::symmetric(
            ShowcaseSpacing::STANDARD,
            ShowcaseSpacing::STANDARD,
        ))
        .background(ShowcasePalette::SURFACE_SUBTLE)
        .border(Border {
            width: 1.0,
            radius: ShowcaseRadii::TRAY,
            color: ShowcasePalette::BORDER_SUBTLE,
        })
}

pub fn create_vertical_example_container() -> VBox {
    VBox::new(Dimension::Percent(100.0), Dimension::Auto)
        .direction(FlexDirection::Column)
        .gap(ShowcaseSpacing::SMALL)
        .padding(Padding::symmetric(
            ShowcaseSpacing::STANDARD,
            ShowcaseSpacing::STANDARD,
        ))
        .background(ShowcasePalette::SURFACE_SUBTLE)
        .border(Border {
            width: 1.0,
            radius: ShowcaseRadii::TRAY,
            color: ShowcasePalette::BORDER_SUBTLE,
        })
}

pub fn create_example_label(label: &str) -> Box<dyn Component> {
    Box::new(
        Text::new(label)
            .font_size(ShowcaseTypography::BODY)
            .with_color(ShowcasePalette::TEXT_SECONDARY),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_section_stacks_title_description_and_content_vertically() {
        let mut section = create_example_section("Basic", "Description");
        section.add_child(create_example_label("Example"));
        section.layout_children();
        let rects = section.get_child_rects();

        assert_eq!(rects.len(), 3);
        assert!(rects[1].y > rects[0].y, "description should be below title");
        assert!(
            rects[2].y > rects[1].y,
            "content should be below description"
        );
        assert_eq!(rects[1].x, rects[0].x);
        assert_eq!(rects[2].x, rects[0].x);
        assert_eq!(section.background, Some(ShowcasePalette::SURFACE));
        assert_eq!(section.padding.left, ShowcaseSpacing::MEDIUM);
        assert_eq!(
            section.border.as_ref().map(|border| border.radius),
            Some(ShowcaseRadii::SECTION)
        );
    }

    #[test]
    fn showcase_page_uses_one_coordinated_header_and_section_system() {
        let mut container = create_showcase_page("Title", "Description");
        container.add_child(Box::new(create_example_section("Example", "Body")));
        container.layout_children();
        let rects = container.get_child_rects();

        assert_eq!(rects.len(), 2);
        assert!(rects[1].y > rects[0].y);
        assert_eq!(rects[1].x, rects[0].x);
        assert_eq!(container.gap, ShowcaseSpacing::MEDIUM);
    }

    #[test]
    fn vertical_example_container_stacks_children() {
        let mut container = create_vertical_example_container();
        container.add_child(create_example_label("A"));
        container.add_child(create_example_label("B"));
        container.layout_children();
        let rects = container.get_child_rects();

        assert_eq!(rects.len(), 2);
        assert!(rects[1].y > rects[0].y);
        assert_eq!(rects[1].x, rects[0].x);
        assert_eq!(container.background, Some(ShowcasePalette::SURFACE_SUBTLE));
        assert_eq!(container.padding.left, ShowcaseSpacing::STANDARD);
        assert_eq!(
            container.border.as_ref().map(|border| border.radius),
            Some(ShowcaseRadii::TRAY)
        );
    }
}
