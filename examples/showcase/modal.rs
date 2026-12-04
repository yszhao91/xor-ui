//! Modal 组件展示
use xor_ui::core::theme::Size;
use xor_ui::core::{ComponentColor, SemanticColor};
use xor_ui::general::{Button, ButtonConfig, ButtonVariant};
use xor_ui::layout::VBox;

use super::layout_helpers::*;

pub struct ModalShowcase {
    pub container: VBox,
}

impl ModalShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Modal 对话框",
            "模态对话框。需要用户处理事务，又不希望跳转页面以致打断工作流程时，可以使用 Modal 在当前页面正中打开一个浮层，承载相应的操作。",
        );

        // 基础用法
        let basic_section =
            create_example_section("基础用法", "最简单的用法，通过按钮触发打开对话框。");
        container.add_child(Box::new(basic_section));

        let basic_button = Button::new(
            ButtonConfig::new("打开对话框")
                .color(ComponentColor::Semantic(SemanticColor::Primary))
                .variant(ButtonVariant::Solid)
                .size(Size::Middle),
        )
        .size(120.0, 32.0);
        container.add_child(Box::new(basic_button));

        // 信息提示
        let info_section =
            create_example_section("信息提示", "各种类型的信息提示，只提供一个按钮用于关闭。");
        container.add_child(Box::new(info_section));

        let info_button = Button::new(
            ButtonConfig::new("信息提示")
                .color(ComponentColor::Semantic(SemanticColor::Info))
                .variant(ButtonVariant::Solid)
                .size(Size::Middle),
        )
        .size(120.0, 32.0);
        container.add_child(Box::new(info_button));

        // 确认对话框
        let confirm_section =
            create_example_section("确认对话框", "使用 confirm() 可以快捷地弹出确认框。");
        container.add_child(Box::new(confirm_section));

        let confirm_button = Button::new(
            ButtonConfig::new("确认对话框")
                .color(ComponentColor::Semantic(SemanticColor::Warning))
                .variant(ButtonVariant::Solid)
                .size(Size::Middle),
        )
        .size(120.0, 32.0);
        container.add_child(Box::new(confirm_button));

        container.layout_children();

        Self { container }
    }
}
