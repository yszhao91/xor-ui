//! List showcase for application and editor selection workflows.

use super::layout_helpers::*;
use xor_ui::core::theme::Size;
use xor_ui::data_display::{List, ListConfig, ListItem, ListItemMeta};
use xor_ui::layout::VBox;

pub struct ListShowcase {
    pub container: VBox,
}

impl ListShowcase {
    pub fn for_viewport(viewport_width: f32) -> Self {
        let content_width = responsive_content_width(viewport_width, 1100.0);
        let mut container = create_showcase_page(
            "List · Structured collections",
            "Review selectable rows, metadata hierarchy, disabled states, density, and empty data in real application workflows.",
        );

        let mut selection = create_example_section(
            "Scene and build targets",
            "Pointer selection and hover use the shared runtime event path. Metadata remains readable without turning every row into a card.",
        );
        let mut selection_stage = create_horizontal_example_container();
        selection_stage.add_child(Box::new(
            List::new(ListConfig::new().bordered(true).size(Size::Middle))
                .width(content_width)
                .items([
                    ListItem::meta(
                        "player",
                        ListItemMeta::new("Player")
                            .avatar("P")
                            .description("6 components · runtime controlled"),
                    ),
                    ListItem::meta(
                        "camera",
                        ListItemMeta::new("Main Camera")
                            .avatar("C")
                            .description("Perspective · 60° field of view"),
                    ),
                    ListItem::meta(
                        "lighting",
                        ListItemMeta::new("Lighting Bake")
                            .avatar("L")
                            .description("Unavailable while shaders compile"),
                    )
                    .disabled(true),
                ]),
        ));
        selection_stage.layout_children();
        selection.add_child(Box::new(selection_stage));
        selection.layout_children();
        container.add_child(Box::new(selection));

        let mut density = create_example_section(
            "Dense production queues",
            "Small rows support build queues, logs, layers, and resource browsers while preserving selection and disabled-state contrast.",
        );
        let mut density_stage = create_horizontal_example_container();
        density_stage.add_child(Box::new(
            List::new(ListConfig::new().bordered(true).size(Size::Small))
                .width(content_width)
                .items([
                    ListItem::new("windows", "Windows x64 · Ready"),
                    ListItem::new("linux", "Linux Vulkan · Building"),
                    ListItem::new("macos", "macOS Metal · Queued"),
                    ListItem::new("server", "Dedicated server · Disabled").disabled(true),
                ]),
        ));
        density_stage.layout_children();
        density.add_child(Box::new(density_stage));
        density.layout_children();
        container.add_child(Box::new(density));

        let mut empty = create_example_section(
            "Empty state",
            "A stable empty collection keeps the same surface and semantic hierarchy instead of collapsing into an accidental blank region.",
        );
        let mut empty_stage = create_horizontal_example_container();
        empty_stage.add_child(Box::new(
            List::new(ListConfig::new().bordered(true))
                .width(content_width)
                .items(std::iter::empty::<ListItem>()),
        ));
        empty_stage.layout_children();
        empty.add_child(Box::new(empty_stage));
        empty.layout_children();
        container.add_child(Box::new(empty));

        container.layout_children();
        Self { container }
    }
}

fn responsive_content_width(viewport_width: f32, maximum: f32) -> f32 {
    (viewport_width - 136.0).clamp(260.0, maximum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_showcase_stacks_product_scenarios() {
        let showcase = ListShowcase::for_viewport(420.0);
        let rects = showcase.container.get_child_rects();

        assert_eq!(rects.len(), 4);
        assert!(rects.windows(2).all(|pair| pair[1].y > pair[0].y));
        assert_eq!(responsive_content_width(420.0, 1100.0), 284.0);
    }
}
