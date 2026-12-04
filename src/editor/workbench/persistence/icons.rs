//! 原内置图标迁移仅处理已发布旧资源，不改用户标题。
use super::*;
pub(super) fn restore_tab_icons(root: &mut DockNode) {
    match root {
        DockNode::Panel { tabs, .. } => {
            for tab in tabs {
                // 只迁移已发布的内置旧默认；其它显式插件图标和用户标题保持原值。
                let old_default = matches!(
                    (tab.key.as_str(), tab.icon.as_deref()),
                    ("scene", Some("frame")) | ("ai_assistant", Some("assistant"))
                );
                if tab.icon.is_none() || old_default {
                    tab.icon = EditorWorkbench::dock_panel_icon(&tab.key)
                        .map(|icon| icon.key().to_string());
                }
            }
        }
        DockNode::Split { first, second, .. } => {
            restore_tab_icons(first);
            restore_tab_icons(second);
        }
    }
}
