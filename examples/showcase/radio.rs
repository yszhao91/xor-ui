//! Radio showcase.
//!
//! Goal for this page: Ant Design-like single choice controls with individual
//! states, real RadioGroup interaction, vertical/horizontal layout, disabled
//! options, and button-style groups.

use super::layout_helpers::*;
use xor_ui::core::component::{Component, ComponentTransform, EventPropagation};
use xor_ui::core::layout_props::LayoutProps;
use xor_ui::core::transform::Transform2D;
use xor_ui::core::{Point, Rect, UIRenderContext, UiEvent};
use xor_ui::data_entry::{
    Radio, RadioButtonStyle, RadioConfig, RadioGroup, RadioGroupDirection, RadioGroupOptionType,
    RadioOption,
};
use xor_ui::impl_component_layout_props;
use xor_ui::layout::{AlignItems, Dimension, FlexDirection, FlexWrap, HBox, VBox};

pub struct RadioShowcase {
    pub container: VBox,
}

impl RadioShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Radio",
            "Single selection control with checked, unchecked, disabled, group, vertical, horizontal, and button-style states.",
        );

        let mut basic = create_example_section(
            "Basic",
            "A single radio can be selected by clicking the circle or label.",
        );
        let mut row = Self::row();
        row.add_child(Box::new(Radio::new(RadioConfig::new().label("Radio"))));
        row.add_child(Box::new(Radio::new(
            RadioConfig::new().label("Checked").checked(true),
        )));
        row.layout_children();
        basic.add_child(Box::new(row));
        basic.layout_children();
        container.add_child(Box::new(basic));

        let mut states = create_example_section(
            "States",
            "Unchecked, checked, disabled, and disabled checked states.",
        );
        let mut row = Self::row();
        row.add_child(Box::new(Radio::new(RadioConfig::new().label("Unchecked"))));
        row.add_child(Box::new(Radio::new(
            RadioConfig::new().label("Checked").checked(true),
        )));
        row.add_child(Box::new(Radio::new(
            RadioConfig::new().label("Disabled").disabled(true),
        )));
        row.add_child(Box::new(Radio::new(
            RadioConfig::new()
                .label("Disabled checked")
                .checked(true)
                .disabled(true),
        )));
        row.layout_children();
        states.add_child(Box::new(row));
        states.layout_children();
        container.add_child(Box::new(states));

        let mut groups = create_example_section(
            "RadioGroup",
            "RadioGroup owns the selected value and keeps options mutually exclusive.",
        );
        let mut group_column = VBox::new(Dimension::Percent(100.0), Dimension::Auto)
            .direction(FlexDirection::Column)
            .gap(ShowcaseSpacing::STANDARD);
        group_column.add_child(Box::new(
            RadioGroup::new(vec![
                RadioOption::new("apple", "Apple"),
                RadioOption::new("pear", "Pear"),
                RadioOption::new("orange", "Orange"),
                RadioOption::new("grape", "Grape").disabled(true),
            ])
            .direction(RadioGroupDirection::Horizontal)
            .value("apple"),
        ));
        group_column.add_child(Box::new(
            RadioGroup::new(vec![
                RadioOption::new("read", "Read"),
                RadioOption::new("write", "Write"),
                RadioOption::new("execute", "Execute").disabled(true),
            ])
            .direction(RadioGroupDirection::Vertical)
            .value("write"),
        ));
        group_column.layout_children();
        groups.add_child(Box::new(group_column));
        groups.layout_children();
        container.add_child(Box::new(groups));

        let mut button_groups = create_example_section(
            "Button style",
            "RadioGroup can render button-style options with solid or outline selection.",
        );
        let mut button_column = VBox::new(Dimension::Percent(100.0), Dimension::Auto)
            .direction(FlexDirection::Column)
            .gap(ShowcaseSpacing::STANDARD);
        button_column.add_child(Box::new(
            RadioGroup::new(vec![
                RadioOption::new("day", "Day"),
                RadioOption::new("week", "Week"),
                RadioOption::new("month", "Month"),
            ])
            .option_type(RadioGroupOptionType::Button)
            .button_style(RadioButtonStyle::Solid)
            .value("week"),
        ));
        button_column.add_child(Box::new(
            RadioGroup::new(vec![
                RadioOption::new("grid", "Grid"),
                RadioOption::new("list", "List"),
                RadioOption::new("timeline", "Timeline").disabled(true),
            ])
            .option_type(RadioGroupOptionType::Button)
            .button_style(RadioButtonStyle::Outline)
            .value("grid"),
        ));
        button_column.layout_children();
        button_groups.add_child(Box::new(button_column));
        button_groups.layout_children();
        container.add_child(Box::new(button_groups));

        let mut controlled = create_example_section(
            "Interactive value",
            "The selected value text is updated by the RadioGroup event path.",
        );
        controlled.add_child(Box::new(RadioValueDemo::new()));
        controlled.layout_children();
        container.add_child(Box::new(controlled));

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

struct RadioValueDemo {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    group: RadioGroup,
    size: (f32, f32),
}

impl RadioValueDemo {
    fn new() -> Self {
        let group = RadioGroup::new(vec![
            RadioOption::new("move", "Move"),
            RadioOption::new("rotate", "Rotate"),
            RadioOption::new("scale", "Scale"),
        ])
        .direction(RadioGroupDirection::Horizontal)
        .value("move");

        Self {
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            group,
            size: (360.0, 64.0),
        }
    }

    fn update_child_transform(&mut self) {
        self.group.transform_mut().set_position(0.0, 28.0);
        self.group.update_transform(&self.transform.world_transform);
    }
}

impl Component for RadioValueDemo {
    impl_component_layout_props!();

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }

    fn transform(&self) -> &ComponentTransform {
        &self.transform
    }

    fn transform_mut(&mut self) -> &mut ComponentTransform {
        &mut self.transform
    }

    fn local_bounds(&self) -> Rect {
        Rect::new(0.0, 0.0, self.size.0, self.size.1)
    }

    fn update_transform(&mut self, parent_world: &Transform2D) -> bool {
        let changed = self.transform.update_world_transform(parent_world);
        self.update_child_transform();
        changed
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        ctx.draw_text(
            &format!("Selected: {}", self.group.get_value()),
            Point::new(0.0, 8.0),
            xor_ui::core::TextAlign::Left,
            xor_ui::core::TextBaseline::Middle,
            ShowcasePalette::TEXT_SECONDARY,
            ShowcaseTypography::BODY,
        );
        self.group.transform_mut().set_position(0.0, 28.0);
        Component::render(&mut self.group, ctx);
    }

    fn handle_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.update_child_transform();
        self.group.handle_event(ctx, event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xor_ui::EventCtx;

    #[test]
    fn radio_value_demo_updates_selected_value() {
        let mut demo = RadioValueDemo::new();
        demo.update_transform(&Transform2D::identity());

        assert_eq!(demo.group.get_value(), "move");
        assert_eq!(
            demo.handle_event(
                &mut EventCtx::default(),
                &UiEvent::pointer_click(Point::new(92.0, 40.0)),
            ),
            EventPropagation::Stop
        );
        assert_eq!(demo.group.get_value(), "rotate");
    }

    #[test]
    fn radio_showcase_sections_stack_vertically() {
        let showcase = RadioShowcase::new();
        let rects = showcase.container.get_child_rects();

        assert!(
            rects.len() >= 6,
            "coordinated page header and showcase sections should be present"
        );
        for pair in rects.windows(2) {
            assert!(
                pair[1].y > pair[0].y,
                "radio showcase children should stack vertically: {:?} then {:?}",
                pair[0],
                pair[1]
            );
        }
    }
}
