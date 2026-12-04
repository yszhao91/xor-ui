//! 仅连接真实反馈：菜单选择、Tooltip hover、Alert关闭与Modal动作回传。
use super::widgets::{action_button, label, SharedActions};
use xor_ui::{Alert, AlertConfig, LayoutContainer, Menu, MenuItem, Tooltip, TooltipPlacement};

pub(super) fn build(root: &mut LayoutContainer, actions: &SharedActions) {
    root.add_child(Box::new(label(
        "菜单 / Menu：选择命令后记录实际命令键，不执行系统文件操作",
    )));
    root.add_child(Box::new(
        Menu::horizontal(vec![
            MenuItem::new("file", "文件 / File")
                .width(140.0)
                .children(vec![
                    MenuItem::new("new", "新建 / New"),
                    MenuItem::new("save", "保存 / Save"),
                ]),
            MenuItem::new("view", "视图 / View")
                .width(140.0)
                .children(vec![
                    MenuItem::new("reset", "重置视图 / Reset"),
                    MenuItem::new("disabled", "不可用 / Disabled").disabled(true),
                ]),
        ])
        .size(880.0, 36.0),
    ));
    root.add_child(Box::new(label("提示 / Tooltip：鼠标悬停在下方按钮")));
    root.add_child(Box::new(
        Tooltip::new(
            "悬停说明 / Hover",
            "来自xor-ui的真实悬停提示 / Real tooltip",
        )
        .placement(TooltipPlacement::Bottom)
        .size(240.0, 36.0),
    ));
    root.add_child(Box::new(label("提醒 / Alert：关闭后由原组件保存关闭状态")));
    root.add_child(Box::new(
        Alert::new(AlertConfig::new("这是演示信息，不是业务错误 / Example notice").closable(true))
            .size(880.0, 56.0),
    ));
    root.add_child(Box::new(label(
        "模态框 / Modal：打开、确认、取消、Escape及标题栏拖动",
    )));
    root.add_child(Box::new(action_button("打开对话框 / Open", actions, true)));
}
