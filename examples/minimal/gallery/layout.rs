//! 标签激活与可滚动/换行布局直接复用公开Tabs、FlexBox和Container。
use super::widgets::{SharedActions, action_button, label, row};
use xor_ui::{LayoutContainer, Tab, TabType, Tabs, TabsConfig, TypographyText};

pub(super) fn build(root: &mut LayoutContainer, actions: &SharedActions) {
    root.add_child(Box::new(label(
        "标签页 / Tabs：点击切换，当前内容同步显示在下方",
    )));
    let mut tabs = Tabs::new(
        TabsConfig {
            active_key: "scene".into(),
            tab_type: TabType::Card,
            ..Default::default()
        },
        vec![
            Tab::new("scene", "场景 / Scene"),
            Tab::new("material", "材质 / Material"),
            Tab::new("history", "历史 / History"),
        ],
    );
    tabs.size = (880.0, 44.0);
    root.add_child(Box::new(tabs));
    root.add_child(Box::new(
        TypographyText::new("当前面板：场景 / Scene")
            .font_size(18.0)
            .with_size(880.0, 60.0),
    ));
    root.add_child(Box::new(label(
        "水平自动换行 / Flex wrap：缩放窗口观察布局；点击任一操作",
    )));
    let mut tools = row();
    for name in [
        "选择 / Select",
        "平移 / Move",
        "旋转 / Rotate",
        "缩放 / Scale",
        "复制 / Copy",
    ] {
        tools.add_child(Box::new(action_button(name, actions, false)));
    }
    root.add_child(Box::new(tools));
    root.add_child(Box::new(label(
        "纵向滚动 / Scroll：下方20行刻意超出视口；滚轮与滚动条由原容器处理",
    )));
    for n in 1..=20 {
        root.add_child(Box::new(label(&format!("布局条目 / Layout item {n:02}"))));
    }
}
