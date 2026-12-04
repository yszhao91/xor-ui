//! Card component showcase.

use super::layout_helpers::*;
use xor_ui::data_display::card::{Card, CardSize};
use xor_ui::layout::{AlignItems, VBox};

pub struct CardShowcase {
    pub container: VBox,
}

impl CardShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Card 卡片",
            "通用信息容器，覆盖基础内容、标题、无边框、hover、extra、small 和 loading 状态。",
        );

        let mut basic = create_example_section(
            "Basic",
            "基础卡片和带标题卡片都应在响应式行内容器里稳定排列。",
        );
        let mut basic_row =
            create_horizontal_example_container().align_items(AlignItems::FlexStart);
        basic_row.add_child(Box::new(
            Card::default().content("这是一个基础卡片，包含简单的内容展示。"),
        ));
        basic_row.add_child(Box::new(
            Card::default()
                .title("卡片标题")
                .content("这是一个带标题的卡片，标题区域有分割线。"),
        ));
        basic_row.add_child(Box::new(
            Card::default()
                .title("无边框卡片")
                .bordered(false)
                .content("这是一个无边框卡片，适合放在已有容器中。"),
        ));
        basic.add_child(Box::new(basic_row));
        container.add_child(Box::new(basic));

        let mut styles =
            create_example_section("Styles", "Hoverable、Small 和 Extra 覆盖常用卡片样式扩展。");
        let mut style_row =
            create_horizontal_example_container().align_items(AlignItems::FlexStart);
        style_row.add_child(Box::new(
            Card::default()
                .title("可悬停卡片")
                .hoverable(true)
                .content("鼠标悬停时会更新交互状态。"),
        ));
        style_row.add_child(Box::new(
            Card::default()
                .title("小尺寸卡片")
                .size(CardSize::Small)
                .content("小尺寸卡片使用更紧凑的内边距。"),
        ));
        style_row.add_child(Box::new(
            Card::default()
                .title("带额外内容")
                .extra("更多")
                .content("标题右侧可以显示额外操作。"),
        ));
        styles.add_child(Box::new(style_row));
        container.add_child(Box::new(styles));

        let mut loading =
            create_example_section("Loading", "加载中状态会保留卡片尺寸并渲染占位反馈。");
        let mut loading_row =
            create_horizontal_example_container().align_items(AlignItems::FlexStart);
        loading_row.add_child(Box::new(
            Card::default()
                .title("加载中")
                .loading(true)
                .content("内容加载中..."),
        ));
        loading.add_child(Box::new(loading_row));
        container.add_child(Box::new(loading));

        container.layout_children();

        Self { container }
    }
}
