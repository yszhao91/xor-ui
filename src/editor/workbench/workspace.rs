//! 创作/协作工作区只重排原 Dock 标签，不复制文档、面板会话或执行状态。
use super::*;
pub(in crate::editor::workbench) mod containers;
#[cfg(test)]
mod dock_header_action_tests;
#[cfg(test)]
mod panel_view_tests;
mod panel_views;
mod regions;
mod regions_migration;
pub(in crate::editor::workbench) mod sidebars;
pub(in crate::editor::workbench) mod view_regions;

const SCENE: &str = "window/workspace/scene";
const AI: &str = "window/workspace/ai";

fn ai_group(node: &DockNode) -> bool {
    match node {
        DockNode::Panel { tabs, .. } => {
            tabs.iter().any(|tab| tab.key == "ai_assistant")
                && tabs
                    .iter()
                    .any(|tab| matches!(tab.key.as_str(), "scene" | "inspector"))
        }
        DockNode::Split { first, second, .. } => ai_group(first) || ai_group(second),
    }
}

pub(in crate::editor::workbench) fn restore_tabs(node: &mut DockNode, tabs: &[DockPanelTab]) {
    match node {
        DockNode::Panel { tabs: target, .. } => {
            for tab in target {
                if let Some(original) = tabs.iter().find(|original| original.key == tab.key) {
                    *tab = original.clone();
                }
            }
        }
        DockNode::Split { first, second, .. } => {
            restore_tabs(first, tabs);
            restore_tabs(second, tabs);
        }
    }
}

impl EditorWorkbench {
    pub(super) fn workspace_is_ai(&self) -> bool {
        if self.profile.layout.sidebar_function_tabs {
            return self
                .dock_layout
                .get_active_panel_rects()
                .iter()
                .any(|(key, _)| key == "ai_assistant");
        }
        self.dock_layout.root.as_ref().is_some_and(ai_group)
    }

    pub(super) fn apply_workspace_command(&mut self, key: &str) -> bool {
        let collaborative = match key {
            SCENE => false,
            AI => true,
            _ => return false,
        };
        if self.mode != WorkbenchMode::Main {
            return false;
        }
        // 只移动本窗口现有标签。已浮出的标签或用户关闭的面板不能被隐式复制回来。
        let tabs = self.all_panels();
        self.dock_layout.cancel_active_drag();
        self.dock_layout.root = Some(Self::build_dock_root_for_domain(
            self.dock_bounds().width,
            self.size.1,
            self.profile.layout,
            self.profile.dock_labels,
        ));
        self.normalize_terminal_views();
        let defaults = self.dock_layout.all_tabs();
        for tab in defaults {
            if !tabs.iter().any(|old| old.key == tab.key) {
                self.dock_layout.take_tab_by_key(&tab.key);
            }
        }
        if let Some(root) = self.dock_layout.root.as_mut() {
            restore_tabs(root, &tabs);
        }
        for tab in tabs {
            if self.dock_layout.contains_tab_key(&tab.key) {
                continue;
            }
            let region = self.default_region_for_new_view(&tab.key);
            self.attach_in_region(tab, region);
        }
        // 插件与 Game 标签重新挂回时会改变 active index；协作仍应展示场景。
        self.dock_layout.activate_tab_by_key("project");
        self.dock_layout.activate_tab_by_key("scene");
        if collaborative && self.profile.layout.sidebar_function_tabs {
            if self.dock_layout.contains_tab_key("ai_assistant") {
                self.activate_sidebar_panel("ai_assistant");
            }
        } else if collaborative && let Some(ai) = self.dock_layout.take_tab_by_key("ai_assistant") {
            let target = if self.size.0 >= 900.0 && self.dock_layout.contains_tab_key("inspector") {
                "inspector"
            } else {
                "scene"
            };
            if !self.dock_layout.attach_tab_relative_to_key(
                ai.clone(),
                target,
                crate::DockDirection::Center,
            ) {
                self.attach_in_region(
                    ai,
                    super::workspace::view_regions::ViewRegion::SecondarySidebar,
                );
            }
            self.dock_layout.activate_tab_by_key("ai_assistant");
        } else {
            self.dock_layout.activate_tab_by_key("inspector");
        }
        self.dock_layout.layout();
        true
    }

    pub(super) fn append_workspace_menu(items: &mut [MenuItem], show_ai: bool) {
        if let Some(window) = items.iter_mut().find(|item| item.key == "window") {
            let mut presets = vec![MenuItem::new("scene", t("workspace.scene"))];
            if show_ai {
                presets.push(MenuItem::new("ai", t("workspace.ai")));
            }
            window.children.insert(
                0,
                MenuItem::new("workspace", t("workspace.layouts")).children(presets),
            );
        }
    }

    pub(super) fn append_workspace_toolbar(items: &mut Vec<ToolbarItem>, width: f32) {
        let used = items.iter().map(|item| item.width + 4.0).sum::<f32>() + 16.0;
        if width < used + 224.0 {
            return;
        }
        let index = items
            .iter()
            .position(|item| item.placement == ToolbarItemPlacement::End)
            .unwrap_or(items.len());
        items.splice(
            index..index,
            [
                ToolbarItem::toggle(SCENE, t("workspace.scene"), 104.0)
                    .icon(crate::SemanticIcon::Scene)
                    .placement(ToolbarItemPlacement::End)
                    .tooltip(t("workspace.scene_hint")),
                ToolbarItem::toggle(AI, t("workspace.ai"), 104.0)
                    .icon(crate::SemanticIcon::Assistant)
                    .placement(ToolbarItemPlacement::End)
                    .tooltip(t("workspace.ai_hint")),
            ],
        );
    }

    pub(super) fn synchronize_workspace_toolbar(&mut self) {
        let ai = self.workspace_is_ai();
        let available = self.dock_layout.contains_tab_key("ai_assistant");
        let scene_main = self
            .dock_layout
            .get_active_panel_rects()
            .iter()
            .any(|(key, rect)| key == "scene" && rect.height >= self.dock_bounds().height * 0.5);
        for item in &mut self.toolbar.items {
            match item.key.as_str() {
                SCENE => item.active = !ai && scene_main,
                AI => {
                    item.active = ai;
                    item.disabled = !available;
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod container_runtime_tests;
