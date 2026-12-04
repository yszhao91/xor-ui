//! Layout 布局组件展示
use xor_ui::layout::VBox;

use super::layout_helpers::*;

pub struct LayoutShowcase {
    pub container: VBox,
}

impl LayoutShowcase {
    pub fn new() -> Self {
        let mut container = create_showcase_page(
            "Layout 布局",
            "协助进行页面级整体布局。包含 Header（顶部导航）、Sider（侧边栏）、Content（内容区）、Footer（底部）等组件。",
        );

        // 基础布局说明
        let basic_section = create_example_section(
            "基础布局",
            "Layout 组件提供了经典的上-中-下布局结构，可以配合 Sider 实现侧边栏布局。Header、Content、Footer 等组件用于构建完整的页面布局。",
        );
        container.add_child(Box::new(basic_section));

        container.layout_children();

        Self { container }
    }
}
