//! Dropdown showcase.

use super::layout_helpers::*;
use xor_ui::VBox;
use xor_ui::core::SemanticIcon;
use xor_ui::layout::AlignItems;
use xor_ui::navigation::{Dropdown, DropdownItem, DropdownPlacement, DropdownTrigger};

pub struct DropdownShowcase {
    pub container: VBox,
}

impl DropdownShowcase {
    fn sample_items() -> Vec<DropdownItem> {
        vec![
            DropdownItem::new("open", "Open").icon(SemanticIcon::Back),
            DropdownItem::new("save", "Save").icon(SemanticIcon::Save),
            DropdownItem::new("settings", "Settings").icon(SemanticIcon::Settings),
            DropdownItem::new("disabled", "Disabled").disabled(true),
            DropdownItem::new("delete", "Delete").danger(true),
        ]
    }

    fn editor_items() -> Vec<DropdownItem> {
        vec![
            DropdownItem::new("empty", "Empty Object").icon(SemanticIcon::Plus),
            DropdownItem::new("light", "Light")
                .icon(SemanticIcon::Info)
                .children(vec![
                    DropdownItem::new("point-light", "Point Light"),
                    DropdownItem::new("spot-light", "Spot Light"),
                ]),
            DropdownItem::new("camera", "Camera").icon(SemanticIcon::Search),
            DropdownItem::new("delete", "Delete Selected")
                .icon(SemanticIcon::Delete)
                .danger(true),
        ]
    }

    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Dropdown 下拉菜单",
            "用于工具按钮的附加操作、资源创建菜单、Inspector 更多操作和右键上下文入口。",
        );

        let mut trigger_section = create_example_section(
            "触发方式",
            "Click、Hover 和 ContextMenu 是编辑器里最常用的触发方式。",
        );
        let mut trigger_row = create_horizontal_example_container().align_items(AlignItems::Center);
        for (label, trigger) in [
            ("Click", DropdownTrigger::Click),
            ("Hover", DropdownTrigger::Hover),
            ("Context Menu", DropdownTrigger::ContextMenu),
        ] {
            trigger_row.add_child(Box::new(
                Dropdown::new(label, Self::sample_items())
                    .trigger(trigger)
                    .size(150.0, 32.0),
            ));
        }
        trigger_section.add_child(Box::new(trigger_row));
        container.add_child(Box::new(trigger_section));

        let mut editor_section = create_example_section(
            "编辑器菜单",
            "典型场景：创建节点、导入资源、批量操作和面板选项。",
        );
        let mut editor_row = create_horizontal_example_container().align_items(AlignItems::Center);
        editor_row.add_child(Box::new(
            Dropdown::new("Create", Self::editor_items())
                .trigger(DropdownTrigger::Click)
                .size(130.0, 32.0),
        ));
        editor_row.add_child(Box::new(
            Dropdown::new("Import", Self::sample_items())
                .trigger(DropdownTrigger::Click)
                .placement(DropdownPlacement::BottomCenter)
                .size(130.0, 32.0),
        ));
        editor_row.add_child(Box::new(
            Dropdown::new("More", Self::sample_items())
                .trigger(DropdownTrigger::Click)
                .placement(DropdownPlacement::BottomRight)
                .size(130.0, 32.0),
        ));
        editor_section.add_child(Box::new(editor_row));
        container.add_child(Box::new(editor_section));

        container.layout_children();

        Self { container }
    }
}
