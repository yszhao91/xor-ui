//! 产品交互控制台唯一映射到原终端；常用Panel视图按需组装，不创建第二执行器。
use super::super::*;
use super::view_regions::ViewRegion;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn configure_view_headers(&mut self) {
        if self.profile.terminal_enabled {
            let state = Arc::clone(&self.state);
            self.dock_layout.set_header_actions(move |key| {
                if key != "terminal" {
                    return Vec::new();
                }
                // 标题/命中先于持锁的正文回调；只读原会话身份，不维护活动会话缓存。
                let source_token = state
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .terminal
                    .id();
                vec![
                    crate::DockHeaderAction {
                        command: "terminal/new",
                        icon: "codicon:add",
                        tooltip: "新建PowerShell终端",
                        source_token: None,
                    },
                    crate::DockHeaderAction {
                        command: "terminal/close",
                        icon: "codicon:trash",
                        tooltip: "终止当前终端",
                        source_token: Some(source_token),
                    },
                ]
            });
        }
    }
    pub(in crate::editor::workbench) fn canonical_view_key<'a>(&self, key: &'a str) -> &'a str {
        if self.profile.terminal_enabled && key == "console" {
            "terminal"
        } else {
            key
        }
    }
    /// 旧树保留真实terminal的位置；只有旧console时原位升级，重复身份安全收拢。
    pub(in crate::editor::workbench) fn normalize_terminal_views(&mut self) {
        if !self.profile.terminal_enabled {
            return;
        }
        Self::normalize_terminal_layout(&mut self.dock_layout);
    }
    /// 第一次打开底部Panel时准备已有真实视图；用户移到Sidebar的视图不被抢回。
    pub(in crate::editor::workbench) fn ensure_panel_views(&mut self, requested: &str) {
        if self.mode != WorkbenchMode::Main
            || !self.profile.compact_shell
            || !self.profile.terminal_enabled
            || !matches!(requested, "terminal" | "output_log")
        {
            return;
        }
        if self.dock_layout.contains_tab_key(requested)
            && self.view_region(requested) != ViewRegion::Panel
        {
            return;
        }
        for (key, label) in [
            ("output_log", t("editor.output_log")),
            ("terminal", t("terminal.title")),
        ] {
            if self.dock_layout.contains_tab_key(key) || self.sidebar_detached_keys.contains(key) {
                continue;
            }
            self.attach_in_region(Self::dock_panel_tab(key, &label, ""), ViewRegion::Panel);
        }
    }
}

impl EditorWorkbench {
    /// 原console别名在候选或本窗原Dock上原位归一，保持Tab实例与作者不变。
    pub(in crate::editor::workbench) fn normalize_terminal_layout(dock: &mut DockLayout) {
        if dock.contains_tab_key("terminal") {
            dock.take_tab_by_key("console");
        } else {
            fn rename(node: &mut DockNode) {
                match node {
                    DockNode::Panel { tabs, .. } => {
                        for tab in tabs {
                            if tab.key == "console" {
                                let template = EditorWorkbench::dock_panel_tab(
                                    "terminal",
                                    &t("terminal.title"),
                                    "",
                                );
                                tab.key = template.key;
                                tab.label = template.label;
                                tab.icon = template.icon;
                                tab.closable = template.closable;
                            }
                        }
                    }
                    DockNode::Split { first, second, .. } => {
                        rename(first);
                        rename(second);
                    }
                }
            }
            if let Some(root) = dock.root.as_mut() {
                rename(root);
            }
        }
    }
}
