//! Popover showcase for contextual editor and application actions.

use super::layout_helpers::*;
use xor_ui::data_display::{Popover, PopoverConfig, PopoverPlacement, PopoverTrigger};
use xor_ui::layout::{Border, Dimension, FlexDirection, Padding, VBox};

pub struct PopoverShowcase {
    pub container: VBox,
}

impl PopoverShowcase {
    pub fn for_viewport(viewport_width: f32) -> Self {
        let stage_width = (viewport_width - 136.0).clamp(280.0, 760.0);
        let mut container = create_showcase_page(
            "Popover · Context without interruption",
            "Review overlay placement, click and hover triggers, outside-click policy, Escape handling, and readable content hierarchy.",
        );

        let mut contextual = create_example_section(
            "Inspector guidance",
            "This open state is intentionally visible for visual review. The popup is rendered by the shared overlay-aware Popover component.",
        );
        let mut stage = popover_stage(stage_width, 190.0);
        let mut open = Popover::new(
            "Physics material",
            PopoverConfig::new(
                "Controls friction and restitution for every collider using this material.",
            )
            .title("Shared asset")
            .placement(PopoverPlacement::BottomLeft)
            .trigger(PopoverTrigger::Click),
        )
        .popup_width((stage_width - 48.0).clamp(220.0, 360.0))
        .size(156.0, 34.0)
        .id("popover.physics");
        open.set_open(true);
        stage.add_child(Box::new(open));
        stage.layout_children();
        contextual.add_child(Box::new(stage));
        contextual.layout_children();
        container.add_child(Box::new(contextual));

        let mut triggers = create_example_section(
            "Trigger policies",
            "Hover supports passive help, click supports deliberate tools, focus supports keyboard users, and context-menu supports scene commands.",
        );
        let mut trigger_row = create_horizontal_example_container();
        trigger_row.add_child(Box::new(
            Popover::simple("Hover help", "Non-blocking contextual guidance.")
                .trigger(PopoverTrigger::Hover)
                .placement(PopoverPlacement::Bottom),
        ));
        trigger_row.add_child(Box::new(
            Popover::simple("Click details", "Persistent until outside click or Escape.")
                .trigger(PopoverTrigger::Click)
                .placement(PopoverPlacement::Bottom),
        ));
        trigger_row.add_child(Box::new(
            Popover::simple("Keyboard focus", "Opens through the shared focus route.")
                .trigger(PopoverTrigger::Focus)
                .placement(PopoverPlacement::Bottom),
        ));
        trigger_row.add_child(Box::new(
            Popover::simple("Context actions", "Rename · Duplicate · Delete")
                .trigger(PopoverTrigger::ContextMenu)
                .placement(PopoverPlacement::BottomRight),
        ));
        trigger_row.layout_children();
        triggers.add_child(Box::new(trigger_row));
        triggers.layout_children();
        container.add_child(Box::new(triggers));

        container.layout_children();
        Self { container }
    }
}

fn popover_stage(width: f32, height: f32) -> VBox {
    VBox::new(Dimension::Fixed(width), Dimension::Fixed(height))
        .direction(FlexDirection::Column)
        .padding(Padding::all(24.0))
        .background(ShowcasePalette::SURFACE_SUBTLE)
        .border(Border {
            width: 1.0,
            radius: ShowcaseRadii::TRAY,
            color: ShowcasePalette::BORDER_SUBTLE,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popover_showcase_reserves_space_for_the_open_overlay() {
        let showcase = PopoverShowcase::for_viewport(420.0);
        let rects = showcase.container.get_child_rects();

        assert_eq!(rects.len(), 3);
        assert!(rects[2].y > rects[1].y);
        let stage = popover_stage(284.0, 190.0);
        assert_eq!(stage.size, (284.0, 190.0));
    }
}
