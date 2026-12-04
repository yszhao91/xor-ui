//! Tag component showcase.

use super::layout_helpers::*;
use xor_ui::data_display::{CheckableTag, Tag, TagColor, TagConfig};
use xor_ui::layout::{AlignItems, VBox};

pub struct TagShowcase {
    pub container: VBox,
}

impl TagShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Tag 标签",
            "用于标记属性、分类和可选过滤条件，覆盖颜色、关闭和可选择状态。",
        );

        let mut colors = create_example_section(
            "Colors",
            "预设色标签使用统一 Token 映射，文本、边框和背景保持一致。",
        );
        let mut color_row = create_horizontal_example_container().align_items(AlignItems::Center);
        for (color, text) in [
            (TagColor::Blue, "蓝色"),
            (TagColor::Green, "绿色"),
            (TagColor::Red, "红色"),
            (TagColor::Orange, "橙色"),
            (TagColor::Purple, "紫色"),
            (TagColor::Cyan, "青色"),
            (TagColor::Magenta, "品红"),
            (TagColor::Gold, "金色"),
        ] {
            color_row.add_child(Box::new(Tag::new(TagConfig::new(text).color(color))));
        }
        colors.add_child(Box::new(color_row));
        container.add_child(Box::new(colors));

        let mut states = create_example_section(
            "States",
            "Closable 和 CheckableTag 验证 hover、close、selected 状态。",
        );
        let mut state_row = create_horizontal_example_container().align_items(AlignItems::Center);
        state_row.add_child(Box::new(Tag::new(
            TagConfig::new("可关闭")
                .color(TagColor::Default)
                .closable(true),
        )));
        state_row.add_child(Box::new(Tag::new(
            TagConfig::new("无边框")
                .color(TagColor::Processing)
                .bordered(false),
        )));
        state_row.add_child(Box::new(CheckableTag::with_text("可选择")));
        state_row.add_child(Box::new(CheckableTag::with_text("已选择").checked(true)));
        states.add_child(Box::new(state_row));
        container.add_child(Box::new(states));

        container.layout_children();

        Self { container }
    }
}
