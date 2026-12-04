//! Button showcase.
//!
//! Goal for this page: Ant Design-like type, variant, color, size, shape,
//! state, icon, block, ghost, and group examples with clean showcase layout.

use super::layout_helpers::*;
use xor_ui::Size;
use xor_ui::core::color_type::ComponentColor;
use xor_ui::core::component::{Component, ComponentTransform, EventPropagation};
use xor_ui::core::layout_props::LayoutProps;
use xor_ui::core::transform::Transform2D;
use xor_ui::core::{IconPosition, Rect, UIRenderContext, UiEvent};
use xor_ui::general::{
    Button, ButtonConfig, ButtonGroup, ButtonGroupConfig, ButtonGroupMode, ButtonShape,
    ButtonVariant, Icon,
};
use xor_ui::impl_component_layout_props;
use xor_ui::layout::{AlignItems, Dimension, FlexDirection, FlexWrap, HBox, VBox};

pub struct ButtonShowcase {
    pub container: VBox,
}

impl ButtonShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Button",
            "Command control with types, semantic colors, variants, shapes, states, icons, block layout, ghost style, and button groups.",
        );

        let mut types = create_example_section(
            "Type",
            "Primary, default, dashed, text, link, and danger buttons use semantic style presets.",
        );
        let mut row = Self::row();
        row.add_child(Box::new(Button::primary("Primary")));
        row.add_child(Box::new(Button::new(ButtonConfig::new("Default"))));
        row.add_child(Box::new(Button::dashed("Dashed")));
        row.add_child(Box::new(Button::text("Text")));
        row.add_child(Box::new(Button::link("Link")));
        row.add_child(Box::new(Button::danger("Danger")));
        row.layout_children();
        types.add_child(Box::new(row));
        types.layout_children();
        container.add_child(Box::new(types));

        let mut variants = create_example_section(
            "Variants",
            "Ant Design 5 style variants share the same ButtonConfig API.",
        );
        let mut row = Self::row();
        for (label, variant) in [
            ("Solid", ButtonVariant::Solid),
            ("Outlined", ButtonVariant::Outlined),
            ("Dashed", ButtonVariant::Dashed),
            ("Filled", ButtonVariant::Filled),
            ("Text", ButtonVariant::Text),
            ("Link", ButtonVariant::Link),
        ] {
            row.add_child(Box::new(Self::variant_button(
                label,
                ComponentColor::primary(),
                variant,
            )));
        }
        row.layout_children();
        variants.add_child(Box::new(row));
        variants.layout_children();
        container.add_child(Box::new(variants));

        let mut colors = create_example_section(
            "Semantic colors",
            "Primary, success, warning, danger, and info colors work with solid buttons.",
        );
        let mut row = Self::row();
        for (label, color) in [
            ("Primary", ComponentColor::primary()),
            ("Success", ComponentColor::success()),
            ("Warning", ComponentColor::warning()),
            ("Danger", ComponentColor::danger()),
            ("Info", ComponentColor::info()),
        ] {
            row.add_child(Box::new(Self::variant_button(
                label,
                color,
                ButtonVariant::Solid,
            )));
        }
        row.layout_children();
        colors.add_child(Box::new(row));
        colors.layout_children();
        container.add_child(Box::new(colors));

        let mut sizes_shapes = create_example_section(
            "Size and shape",
            "Large, middle, small, round, and circle buttons keep stable bounds.",
        );
        let mut row = Self::row();
        row.add_child(Box::new(
            Button::new(
                ButtonConfig::new("Large")
                    .color(ComponentColor::primary())
                    .variant(ButtonVariant::Solid)
                    .size(Size::Large),
            )
            .size(96.0, 40.0),
        ));
        row.add_child(Box::new(Button::primary("Middle").size(88.0, 32.0)));
        row.add_child(Box::new(
            Button::new(
                ButtonConfig::new("Small")
                    .color(ComponentColor::primary())
                    .variant(ButtonVariant::Solid)
                    .size(Size::Small),
            )
            .size(78.0, 24.0),
        ));
        row.add_child(Box::new(Button::primary("Round").size(92.0, 32.0)));
        row.add_child(Box::new(Button::new(
            ButtonConfig::new("Round")
                .color(ComponentColor::primary())
                .variant(ButtonVariant::Solid)
                .shape(ButtonShape::Round),
        )));
        row.add_child(Box::new(
            Button::new(
                ButtonConfig::new("")
                    .color(ComponentColor::primary())
                    .variant(ButtonVariant::Solid)
                    .shape(ButtonShape::Circle)
                    .lucide_icon(Icon::Search),
            )
            .size(32.0, 32.0),
        ));
        row.layout_children();
        sizes_shapes.add_child(Box::new(row));
        sizes_shapes.layout_children();
        container.add_child(Box::new(sizes_shapes));

        let mut states = create_example_section(
            "States",
            "Disabled, loading, ghost, block, and live click feedback are interactive states.",
        );
        let mut states_column = VBox::new(Dimension::Percent(100.0), Dimension::Auto)
            .direction(FlexDirection::Column)
            .gap(ShowcaseSpacing::STANDARD);
        let mut row = Self::row();
        row.add_child(Box::new(Button::primary("Disabled").disabled(true)));
        row.add_child(Box::new(Button::primary("Loading").loading(true)));
        row.add_child(Box::new(Button::primary("Ghost").ghost(true)));
        row.add_child(Box::new(ClickCounterDemo::new()));
        row.layout_children();
        states_column.add_child(Box::new(row));
        let mut block_row = Self::row();
        block_row.add_child(Box::new(
            Button::primary("Block button")
                .block(true)
                .size(360.0, 32.0),
        ));
        block_row.layout_children();
        states_column.add_child(Box::new(block_row));
        states_column.layout_children();
        states.add_child(Box::new(states_column));
        states.layout_children();
        container.add_child(Box::new(states));

        let mut icons = create_example_section(
            "Icons",
            "Lucide icons can be placed left, right, or used as icon-only buttons.",
        );
        let mut row = Self::row();
        row.add_child(Box::new(
            Button::new(
                ButtonConfig::new("Search")
                    .color(ComponentColor::primary())
                    .variant(ButtonVariant::Solid)
                    .lucide_icon(Icon::Search),
            )
            .size(108.0, 32.0),
        ));
        row.add_child(Box::new(
            Button::new(
                ButtonConfig::new("Download")
                    .color(ComponentColor::primary())
                    .variant(ButtonVariant::Solid)
                    .lucide_icon(Icon::Download)
                    .icon_position(IconPosition::Right),
            )
            .size(126.0, 32.0),
        ));
        row.add_child(Box::new(
            Button::new(
                ButtonConfig::new("Save")
                    .variant(ButtonVariant::Outlined)
                    .lucide_icon(Icon::Save),
            )
            .size(92.0, 32.0),
        ));
        row.add_child(Box::new(
            Button::new(
                ButtonConfig::new("")
                    .variant(ButtonVariant::Outlined)
                    .shape(ButtonShape::Circle)
                    .lucide_icon(Icon::Settings),
            )
            .size(32.0, 32.0),
        ));
        row.layout_children();
        icons.add_child(Box::new(row));
        icons.layout_children();
        container.add_child(Box::new(icons));

        let mut groups = create_example_section(
            "Button group",
            "Groups render as one component and radio mode updates selected state on click.",
        );
        let mut row = Self::row();
        row.add_child(Box::new(
            ButtonGroup::new(
                ButtonGroupConfig::new(vec![
                    ButtonConfig::new("Copy"),
                    ButtonConfig::new("Paste"),
                    ButtonConfig::new("Delete").color(ComponentColor::danger()),
                ])
                .gap(0.0),
            )
            .position(0.0, 0.0),
        ));
        row.add_child(Box::new(
            ButtonGroup::new(
                ButtonGroupConfig::new(vec![
                    ButtonConfig::new("Left"),
                    ButtonConfig::new("Center"),
                    ButtonConfig::new("Right"),
                ])
                .mode(ButtonGroupMode::Radio)
                .gap(8.0),
            )
            .selected_index(Some(1)),
        ));
        row.layout_children();
        groups.add_child(Box::new(row));
        groups.layout_children();
        container.add_child(Box::new(groups));

        container.layout_children();
        Self { container }
    }

    fn variant_button(label: &str, color: ComponentColor, variant: ButtonVariant) -> Button {
        Button::new(
            ButtonConfig::new(label)
                .color(color)
                .variant(variant)
                .size(Size::Middle),
        )
    }

    fn row() -> HBox {
        HBox::new(Dimension::Percent(100.0), Dimension::Auto)
            .direction(FlexDirection::Row)
            .gap(ShowcaseSpacing::STANDARD)
            .flex_wrap(FlexWrap::Wrap)
            .align_items(AlignItems::Center)
    }
}

#[cfg(test)]
mod tests;

#[path = "button/click_counter.rs"]
mod click_counter;
use click_counter::ClickCounterDemo;
