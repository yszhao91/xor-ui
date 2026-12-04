//! 文档贡献只改变领域工具；工作台尺寸、停靠、AI、终端及全局菜单保留宿主权威。
use super::*;
pub(super) struct DocumentUiRestore {
    profile: EditorWorkbenchProfile,
    registry: model::SceneEditModeRegistry,
    modes: model::SceneEditModeStack,
    tool: SceneToolMode,
    view: SceneViewMode,
}
impl EditorWorkbench {
    /// 安装当前领域的原有工具/快捷键/视口策略，不替换工作台或布局。
    pub fn install_document_ui_profile(&mut self, domain: EditorWorkbenchProfile) {
        if self.document_profile_base.is_none() {
            self.document_profile_base = Some(self.read_state(|s| DocumentUiRestore {
                profile: self.profile,
                registry: s.scene_edit_mode_registry.clone(),
                modes: s.scene_edit_modes.clone(),
                tool: s.scene_tool,
                view: s.scene_view_mode,
            }));
        }
        let base = self
            .document_profile_base
            .as_ref()
            .expect("已保存宿主贡献")
            .profile;
        self.profile = base;
        self.profile.scene = domain.scene;
        self.profile.interaction = domain.interaction;
        self.profile.tool_shelf_menu_keys = domain.tool_shelf_menu_keys;
        self.profile.ribbon_mode_category = domain.ribbon_mode_category;
        self.profile.show_edit_mode_stack = domain.show_edit_mode_stack;
        self.profile.toolbar_compact = domain.toolbar_compact;
        self.profile.toolbar_wide = domain.toolbar_wide;
        self.profile.toolbar_group = domain.toolbar_group;
        self.profile.toolbar_icon = domain.toolbar_icon;
        self.profile.toolbar_tooltips_are_literal = domain.toolbar_tooltips_are_literal;
        self.profile.edit_mode_pop_label = domain.edit_mode_pop_label;
        self.profile.edit_mode_pop_tooltip = domain.edit_mode_pop_tooltip;
        let profile = self.profile;
        self.with_state(|state| {
            state.document_ui = Some(domain);
            state.profile = profile;
            state.host_panel_catalog_revision = state.host_panel_catalog_revision.wrapping_add(1);
            state.ribbon_category = domain
                .tool_shelf_menu_keys
                .first()
                .copied()
                .unwrap_or("")
                .into();
        });
    }
    /// 恢复宿主工具贡献；不触碰当前用户停靠位置。
    pub fn clear_document_ui_profile(&mut self) {
        let Some(base) = self.document_profile_base.take() else {
            return;
        };
        self.profile = base.profile;
        let profile = self.profile;
        self.with_state(|state| {
            state.scene_edit_mode_registry = base.registry;
            state.scene_edit_modes = base.modes;
            state.scene_tool = base.tool;
            state.scene_view_mode = base.view;
            state.document_ui = None;
            state.document_menu_states.clear();
            state.host_menu_revision = state.host_menu_revision.wrapping_add(1);
            state.profile = profile;
            state.host_panel_catalog_revision = state.host_panel_catalog_revision.wrapping_add(1);
            state.ribbon_category = profile
                .tool_shelf_menu_keys
                .first()
                .copied()
                .unwrap_or("")
                .into();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SemanticIcon;
    #[test]
    fn domain_contributions_restore_modes_without_replacing_shell_layout_or_terminal() {
        let profile = EditorWorkbenchProfile {
            compact_shell: true,
            terminal_enabled: true,
            ..Default::default()
        };
        let mut workbench = EditorWorkbench::new_with_profile(1440.0, 900.0, profile);
        let layout = serde_json::to_value(workbench.dock_layout_snapshot()).unwrap();
        let initial = workbench.scene_edit_mode_stack();
        workbench.install_document_ui_profile(EditorWorkbenchProfile::default());
        workbench.register_scene_edit_mode(SceneEditModeDescriptor::new(
            SceneEditModeId::new("test.domain"),
            "领域",
            SemanticIcon::Tools,
        ));
        workbench.enter_scene_edit_mode(SceneEditModeId::new("test.domain"));
        assert_ne!(workbench.scene_edit_mode_stack(), initial);
        assert!(workbench.profile.terminal_enabled);
        assert!(workbench.profile.compact_shell);
        assert_eq!(
            serde_json::to_value(workbench.dock_layout_snapshot()).unwrap(),
            layout
        );
        workbench.clear_document_ui_profile();
        assert_eq!(workbench.scene_edit_mode_stack(), initial);
        assert_eq!(
            serde_json::to_value(workbench.dock_layout_snapshot()).unwrap(),
            layout
        );
        assert!(workbench.profile.terminal_enabled);
    }
}
