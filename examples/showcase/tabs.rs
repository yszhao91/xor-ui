//! Tabs 标签页组件展示
use xor_ui::core::theme::Size;
use xor_ui::layout::VBox;
use xor_ui::navigation::{Tab, TabType, Tabs, TabsConfig};

use super::layout_helpers::*;

pub struct TabsShowcase {
    pub container: VBox,
}

impl TabsShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Tabs 标签页",
            "选项卡切换组件。提供平级的区域将大块内容进行收纳和展现，保持界面整洁。",
        );

        // Line 类型 Tabs
        let line_section = create_example_section("基础用法 - Line 类型", "");
        container.add_child(Box::new(line_section));

        let tabs_line_config = TabsConfig {
            active_key: "tab1".to_string(),
            tab_type: TabType::Line,
            size: Size::Middle,
            ..Default::default()
        };
        let tabs_line = Tabs::new(
            tabs_line_config,
            vec![
                Tab::new("tab1", "选项卡1"),
                Tab::new("tab2", "选项卡2"),
                Tab::new("tab3", "选项卡3"),
            ],
        );
        container.add_child(Box::new(tabs_line));

        // Card 类型 Tabs
        let card_section = create_example_section("Card 类型", "");
        container.add_child(Box::new(card_section));

        let tabs_card_config = TabsConfig {
            active_key: "card1".to_string(),
            tab_type: TabType::Card,
            size: Size::Middle,
            ..Default::default()
        };
        let tabs_card = Tabs::new(
            tabs_card_config,
            vec![
                Tab::new("card1", "卡片1"),
                Tab::new("card2", "卡片2"),
                Tab::new("card3", "卡片3"),
            ],
        );
        container.add_child(Box::new(tabs_card));

        // Small 尺寸 Tabs
        let small_section = create_example_section("小尺寸", "");
        container.add_child(Box::new(small_section));

        let tabs_small_config = TabsConfig {
            active_key: "small1".to_string(),
            tab_type: TabType::Line,
            size: Size::Small,
            ..Default::default()
        };
        let tabs_small = Tabs::new(
            tabs_small_config,
            vec![
                Tab::new("small1", "小标签1"),
                Tab::new("small2", "小标签2"),
                Tab::new("small3", "小标签3"),
            ],
        );
        container.add_child(Box::new(tabs_small));

        container.layout_children();

        Self { container }
    }
}
