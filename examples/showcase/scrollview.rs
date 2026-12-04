//! ScrollView showcase for large editor and application content.

use super::layout_helpers::*;
use xor_ui::core::theme::Size;
use xor_ui::data_display::{List, ListConfig, ListItem, ListItemMeta};
use xor_ui::general::{Button, ButtonConfig};
use xor_ui::layout::{
    AlignItems, Dimension, FlexDirection, HBox, ScrollDirection, ScrollView, ScrollViewConfig, VBox,
};

pub struct ScrollViewShowcase {
    pub container: VBox,
}

impl ScrollViewShowcase {
    pub fn for_viewport(viewport_width: f32) -> Self {
        let viewport = (viewport_width - 136.0).clamp(280.0, 1100.0);
        let mut container = create_showcase_page(
            "ScrollView · Large content",
            "Review clipped rendering, wheel input, smooth and immediate offsets, scrollbar hover and drag, and nested component event delivery.",
        );

        let mut vertical = create_example_section(
            "Virtual workspace queue",
            "The viewport clips a real List child. Wheel and scrollbar events stay inside the shared component tree and preserve row selection.",
        );
        let mut vertical_stage = create_horizontal_example_container();
        vertical_stage.add_child(Box::new(vertical_queue(viewport, 280.0)));
        vertical_stage.layout_children();
        vertical.add_child(Box::new(vertical_stage));
        vertical.layout_children();
        container.add_child(Box::new(vertical));

        let mut horizontal = create_example_section(
            "Horizontal tool shelf",
            "Wide command groups remain reachable without shrinking primary actions below their usable hit targets.",
        );
        let mut horizontal_stage = create_horizontal_example_container();
        horizontal_stage.add_child(Box::new(horizontal_tools(viewport, 126.0)));
        horizontal_stage.layout_children();
        horizontal.add_child(Box::new(horizontal_stage));
        horizontal.layout_children();
        container.add_child(Box::new(horizontal));

        container.layout_children();
        Self { container }
    }
}

fn vertical_queue(width: f32, height: f32) -> ScrollView {
    let items = [
        ("shader", "Compile shaders", "248 / 248 variants"),
        ("textures", "Stream textures", "1.8 GB resident"),
        ("navmesh", "Bake navigation", "12 tiles remaining"),
        ("lighting", "Bake lighting", "GPU worker active"),
        ("package", "Package game", "Waiting for lighting"),
        ("symbols", "Upload symbols", "Queued"),
        ("server", "Deploy server", "Queued"),
        ("smoke", "Run smoke tests", "Queued"),
    ]
    .into_iter()
    .map(|(key, title, description)| {
        ListItem::meta(
            key,
            ListItemMeta::new(title)
                .avatar(title)
                .description(description),
        )
    });
    let list = List::new(ListConfig::new().bordered(true).size(Size::Middle))
        .width((width - 10.0).max(240.0))
        .items(items);

    let mut config = ScrollViewConfig {
        direction: ScrollDirection::Vertical,
        smooth_scroll: false,
        ..Default::default()
    };
    config.scrollbar.always_show = true;
    config.scrollbar.width = 8.0;

    let mut scroll = ScrollView::with_bounds(config, 0.0, 0.0, width, height);
    scroll.add_child(Box::new(list));
    scroll.layout_children();
    scroll.scroll_to(0.0, 62.0);
    scroll
}

fn horizontal_tools(width: f32, height: f32) -> ScrollView {
    let mut tools = HBox::new(Dimension::Fixed(940.0), Dimension::Fixed(92.0))
        .direction(FlexDirection::Row)
        .align_items(AlignItems::Center)
        .gap(12.0);
    for label in [
        "Select", "Move", "Rotate", "Scale", "Measure", "Terrain", "Foliage",
    ] {
        tools.add_child(Box::new(
            Button::new(ButtonConfig::new(label).size(Size::Middle)).size(116.0, 38.0),
        ));
    }
    tools.layout_children();

    let mut config = ScrollViewConfig {
        direction: ScrollDirection::Horizontal,
        smooth_scroll: false,
        ..Default::default()
    };
    config.scrollbar.always_show = true;

    let mut scroll = ScrollView::with_bounds(config, 0.0, 0.0, width, height);
    scroll.set_content_size(940.0, height);
    scroll.add_child(Box::new(tools));
    scroll.layout_children();
    scroll.scroll_to(84.0, 0.0);
    scroll
}

#[cfg(test)]
mod tests {
    use super::*;
    use xor_ui::Component;

    #[test]
    fn showcase_scrollviews_expose_real_overflow_on_both_axes() {
        let vertical = vertical_queue(300.0, 240.0);
        let horizontal = horizontal_tools(300.0, 126.0);

        assert!(vertical.content_size.1 > vertical.local_bounds().height);
        assert!(horizontal.content_size.0 > horizontal.local_bounds().width);
        assert!(vertical.scroll_offset.y > 0.0);
        assert!(horizontal.scroll_offset.x > 0.0);
    }
}
