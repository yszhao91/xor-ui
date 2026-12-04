//! Alert component showcase.

use super::layout_helpers::*;
use xor_ui::core::semantic_type::SemanticType;
use xor_ui::feedback::{Alert, AlertConfig};
use xor_ui::layout::VBox;

pub struct AlertShowcase {
    pub container: VBox,
}

impl AlertShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Alert 警告提示",
            "用于页面中展示成功、信息、警告、错误等反馈，支持图标、关闭按钮和描述文本。",
        );

        let mut types = create_example_section(
            "Types",
            "四种语义类型共享 AlertConfig，并使用统一语义 icon 渲染。",
        );
        let mut type_column = create_vertical_example_container();
        type_column.add_child(Box::new(Alert::new(
            AlertConfig::new("成功提示的文案")
                .semantic_type(SemanticType::Success)
                .show_icon(true),
        )));
        type_column.add_child(Box::new(Alert::new(
            AlertConfig::new("信息提示的文案")
                .semantic_type(SemanticType::Info)
                .show_icon(true),
        )));
        type_column.add_child(Box::new(Alert::new(
            AlertConfig::new("警告提示的文案")
                .semantic_type(SemanticType::Warning)
                .show_icon(true)
                .closable(true),
        )));
        type_column.add_child(Box::new(Alert::new(
            AlertConfig::new("错误提示的文案")
                .semantic_type(SemanticType::Error)
                .show_icon(true)
                .closable(true),
        )));
        types.add_child(Box::new(type_column));
        container.add_child(Box::new(types));

        let mut descriptions = create_example_section(
            "Description",
            "带描述的 Alert 使用更高容器，标题和说明文本保持垂直节奏。",
        );
        let mut description_column = create_vertical_example_container();
        description_column.add_child(Box::new(Alert::new(
            AlertConfig::new("成功提示")
                .description("这是一条成功提示的详细描述信息。")
                .semantic_type(SemanticType::Success)
                .closable(true)
                .show_icon(true),
        )));
        description_column.add_child(Box::new(Alert::new(
            AlertConfig::new("重要警告")
                .description("可关闭状态会在右侧显示关闭 icon，并响应点击。")
                .semantic_type(SemanticType::Warning)
                .closable(true)
                .show_icon(true),
        )));
        descriptions.add_child(Box::new(description_column));
        container.add_child(Box::new(descriptions));

        container.layout_children();

        Self { container }
    }
}
