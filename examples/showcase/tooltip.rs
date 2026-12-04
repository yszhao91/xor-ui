//! Tooltip showcase.

use super::layout_helpers::*;
use xor_ui::VBox;
use xor_ui::feedback::{Tooltip, TooltipPlacement, TooltipTrigger};
use xor_ui::layout::AlignItems;

pub struct TooltipShowcase {
    pub container: VBox,
}

impl TooltipShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Tooltip 文字提示",
            "用于解释图标按钮、快捷操作和编辑器工具状态，避免把说明文字塞进工具栏。",
        );

        let mut placement_section = create_example_section(
            "位置",
            "编辑器里常用于工具栏按钮、Inspector 字段和 Scene View 控件。",
        );
        let mut placement_row =
            create_horizontal_example_container().align_items(AlignItems::Center);
        for (label, placement) in [
            ("Top", TooltipPlacement::Top),
            ("Bottom", TooltipPlacement::Bottom),
            ("Left", TooltipPlacement::Left),
            ("Right", TooltipPlacement::Right),
        ] {
            placement_row.add_child(Box::new(
                Tooltip::new(label, format!("{label} placement"))
                    .placement(placement)
                    .trigger(TooltipTrigger::Hover)
                    .size(100.0, 32.0),
            ));
        }
        placement_section.add_child(Box::new(placement_row));
        container.add_child(Box::new(placement_section));

        let mut editor_section = create_example_section(
            "编辑器工具提示",
            "按钮只保留命令名，详细语义放在 Tooltip 中。",
        );
        let mut tool_row = create_horizontal_example_container().align_items(AlignItems::Center);
        tool_row.add_child(Box::new(
            Tooltip::new("Move", "Move selected entity (W)")
                .id("tooltip-move")
                .trigger(TooltipTrigger::Hover)
                .placement(TooltipPlacement::Top)
                .size(110.0, 32.0),
        ));
        tool_row.add_child(Box::new(
            Tooltip::new("Rotate", "Rotate selected entity (E)")
                .trigger(TooltipTrigger::Click)
                .placement(TooltipPlacement::Bottom)
                .size(110.0, 32.0),
        ));
        tool_row.add_child(Box::new(
            Tooltip::new("Scale", "Scale selected entity (R)")
                .trigger(TooltipTrigger::Focus)
                .placement(TooltipPlacement::TopRight)
                .size(110.0, 32.0),
        ));
        tool_row.add_child(Box::new(
            Tooltip::new("Snap", "Right click to inspect snap settings")
                .trigger(TooltipTrigger::ContextMenu)
                .placement(TooltipPlacement::Right)
                .size(110.0, 32.0),
        ));
        editor_section.add_child(Box::new(tool_row));
        container.add_child(Box::new(editor_section));

        container.layout_children();

        Self { container }
    }
}
