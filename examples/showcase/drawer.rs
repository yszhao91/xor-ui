//! Drawer showcase for non-destructive secondary workflows.

use super::layout_helpers::*;
use xor_ui::feedback::{Drawer, DrawerConfig, DrawerPlacement};
use xor_ui::layout::VBox;

pub struct DrawerShowcase {
    pub container: VBox,
}

impl DrawerShowcase {
    pub fn for_viewport(viewport_width: f32) -> Self {
        let stage_width = (viewport_width - 136.0).clamp(280.0, 1100.0);
        let mut container = create_showcase_page(
            "Drawer · Secondary workspaces",
            "Review modal layering, panel placement, close affordances, outside-click behavior, and compact layouts without leaving the current task.",
        );

        let mut inspector = create_example_section(
            "Right-side entity settings",
            "A production editor can expose infrequent settings without replacing the scene or losing current selection.",
        );
        let mut inspector_stage = create_horizontal_example_container();
        inspector_stage.add_child(Box::new(
            Drawer::new(
                DrawerConfig::new("Entity settings")
                    .visible(true)
                    .placement(DrawerPlacement::Right)
                    .width((stage_width * 0.44).clamp(176.0, 320.0))
                    .content("Prefab overrides\nReplication: Owner only\nSave policy: Scene"),
            )
            .size(stage_width, 290.0),
        ));
        inspector_stage.layout_children();
        inspector.add_child(Box::new(inspector_stage));
        inspector.layout_children();
        container.add_child(Box::new(inspector));

        let mut command = create_example_section(
            "Bottom command palette",
            "Bottom placement supports command history, build output, and batch actions while keeping the primary workspace visible.",
        );
        let mut command_stage = create_horizontal_example_container();
        command_stage.add_child(Box::new(
            Drawer::new(
                DrawerConfig::new("Build command")
                    .visible(true)
                    .placement(DrawerPlacement::Bottom)
                    .width(152.0)
                    .content("Target: Windows x64\nProfile: Development\nReady to build"),
            )
            .size(stage_width, 260.0),
        ));
        command_stage.layout_children();
        command.add_child(Box::new(command_stage));
        command.layout_children();
        container.add_child(Box::new(command));

        container.layout_children();
        Self { container }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawer_showcase_stacks_full_overlay_stages() {
        let showcase = DrawerShowcase::for_viewport(420.0);
        let rects = showcase.container.get_child_rects();

        assert_eq!(rects.len(), 3);
        assert!(rects[1].y > rects[0].y);
        assert!(rects[2].y > rects[1].y);
    }
}
