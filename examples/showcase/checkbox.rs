//! Checkbox showcase.
//!
//! Goal for this page: clear Ant Design-like checkbox states, group behavior,
//! disabled handling, and a real check-all interaction.

use super::layout_helpers::*;
use xor_ui::core::component::{Component, ComponentTransform, EventPropagation};
use xor_ui::core::layout_props::LayoutProps;
use xor_ui::core::transform::Transform2D;
use xor_ui::core::{Rect, UIRenderContext, UiEvent};
use xor_ui::data_entry::{
    Checkbox, CheckboxConfig, CheckboxGroup, CheckboxGroupDirection, CheckboxOption,
};
use xor_ui::impl_component_layout_props;
use xor_ui::layout::{AlignItems, Dimension, FlexDirection, FlexWrap, HBox, VBox};

pub struct CheckboxShowcase {
    pub container: VBox,
}

impl CheckboxShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Checkbox",
            "Multiple selection control with checked, unchecked, disabled, indeterminate, group, and check-all states.",
        );

        let mut basic = create_example_section(
            "Basic",
            "A single checkbox toggles when the box or label is clicked.",
        );
        let mut basic_row = Self::row();
        basic_row.add_child(Box::new(Checkbox::new(
            CheckboxConfig::new().label("Checkbox"),
        )));
        basic_row.layout_children();
        basic.add_child(Box::new(basic_row));
        basic.layout_children();
        container.add_child(Box::new(basic));

        let mut states = create_example_section(
            "States",
            "Unchecked, checked, indeterminate, disabled, and disabled checked states.",
        );
        let mut states_row = Self::row();
        states_row.add_child(Box::new(Checkbox::new(
            CheckboxConfig::new().label("Unchecked"),
        )));
        states_row.add_child(Box::new(Checkbox::new(
            CheckboxConfig::new().label("Checked").checked(true),
        )));
        states_row.add_child(Box::new(Checkbox::new(
            CheckboxConfig::new()
                .label("Indeterminate")
                .indeterminate(true),
        )));
        states_row.add_child(Box::new(Checkbox::new(
            CheckboxConfig::new().label("Disabled").disabled(true),
        )));
        states_row.add_child(Box::new(Checkbox::new(
            CheckboxConfig::new()
                .label("Disabled checked")
                .checked(true)
                .disabled(true),
        )));
        states_row.layout_children();
        states.add_child(Box::new(states_row));
        states.layout_children();
        container.add_child(Box::new(states));

        let mut group_section = create_example_section(
            "Group",
            "CheckboxGroup supports horizontal and vertical layouts with disabled options.",
        );
        let mut group_col = VBox::new(Dimension::Percent(100.0), Dimension::Auto)
            .direction(FlexDirection::Column)
            .gap(ShowcaseSpacing::STANDARD);
        group_col.add_child(Box::new(
            CheckboxGroup::new(vec![
                CheckboxOption::new("apple", "Apple").checked(true),
                CheckboxOption::new("pear", "Pear"),
                CheckboxOption::new("orange", "Orange"),
                CheckboxOption::new("grape", "Grape").disabled(true),
            ])
            .direction(CheckboxGroupDirection::Horizontal),
        ));
        group_col.add_child(Box::new(
            CheckboxGroup::new(vec![
                CheckboxOption::new("read", "Read").checked(true),
                CheckboxOption::new("write", "Write"),
                CheckboxOption::new("execute", "Execute").disabled(true),
            ])
            .direction(CheckboxGroupDirection::Vertical),
        ));
        group_col.layout_children();
        group_section.add_child(Box::new(group_col));
        group_section.layout_children();
        container.add_child(Box::new(group_section));

        let mut check_all = create_example_section(
            "Check all",
            "The parent checkbox becomes indeterminate when only part of the group is selected.",
        );
        check_all.add_child(Box::new(CheckAllDemo::new()));
        check_all.layout_children();
        container.add_child(Box::new(check_all));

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

struct CheckAllDemo {
    transform: ComponentTransform,
    layout_props: LayoutProps,
    group: CheckboxGroup,
    size: (f32, f32),
}

impl CheckAllDemo {
    fn new() -> Self {
        let group = CheckboxGroup::new(vec![
            CheckboxOption::new("apple", "Apple").checked(true),
            CheckboxOption::new("pear", "Pear"),
            CheckboxOption::new("orange", "Orange"),
        ])
        .direction(CheckboxGroupDirection::Vertical);

        Self {
            transform: ComponentTransform::default(),
            layout_props: LayoutProps::default(),
            group,
            size: (260.0, 132.0),
        }
    }

    fn master_checkbox(&self) -> Checkbox {
        Checkbox::new(
            CheckboxConfig::new()
                .label("Check all")
                .checked(self.group.all_checked())
                .indeterminate(self.group.is_indeterminate()),
        )
    }

    fn update_child_transforms(&mut self) {
        let world = self.transform.world_transform;
        self.group.transform_mut().set_position(0.0, 40.0);
        self.group.update_transform(&world);
    }
}

impl Component for CheckAllDemo {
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
        self.update_child_transforms();
        changed
    }

    fn render_content(&mut self, ctx: &mut UIRenderContext) {
        let mut master = self.master_checkbox();
        Component::render(&mut master, ctx);

        self.group.transform_mut().set_position(0.0, 40.0);
        Component::render(&mut self.group, ctx);
    }

    fn handle_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.update_child_transforms();

        let mut master = self.master_checkbox();
        master.update_transform(&self.transform.world_transform);
        if master.handle_event(ctx, event) == EventPropagation::Stop {
            self.group.check_all(!self.group.all_checked());
            return EventPropagation::Stop;
        }

        self.group.handle_event(ctx, event)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xor_ui::{EventCtx, Point};

    #[test]
    fn check_all_demo_toggles_group_from_master_checkbox() {
        let mut demo = CheckAllDemo::new();
        demo.update_transform(&Transform2D::identity());

        assert!(demo.group.is_indeterminate());
        assert_eq!(
            demo.handle_event(
                &mut EventCtx::default(),
                &UiEvent::pointer_click(Point::new(8.0, 12.0)),
            ),
            EventPropagation::Stop
        );
        assert!(demo.group.all_checked());
    }

    #[test]
    fn checkbox_showcase_sections_stack_vertically() {
        let showcase = CheckboxShowcase::new();
        let rects = showcase.container.get_child_rects();

        assert!(
            rects.len() >= 5,
            "coordinated page header and sections should be present"
        );
        for pair in rects.windows(2) {
            assert!(
                pair[1].y > pair[0].y,
                "checkbox showcase children should stack vertically: {:?} then {:?}",
                pair[0],
                pair[1]
            );
        }
    }
}
