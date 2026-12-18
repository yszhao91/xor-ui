//! 工具栏内容快照、响应式投影与增量同步。

use super::super::super::*;

pub(super) fn toolbar_config(height: f32, profile: &EditorWorkbenchProfile) -> ToolbarConfig {
    ToolbarConfig {
        height,
        padding_x: 8.0,
        gap: if profile.persistent_toolbar() { 2. } else { 4. },
        button_height: if profile.persistent_toolbar() {
            26.
        } else {
            30.
        },
        show_surface: false,
        appearance: if profile.grouped_toolbar && profile.show_edit_mode_stack {
            crate::general::ToolbarAppearance::Ribbon
        } else if profile.grouped_toolbar {
            crate::general::ToolbarAppearance::Grouped
        } else {
            crate::general::ToolbarAppearance::Quiet
        },
        keyboard_navigation: !profile.compact_shell || profile.persistent_toolbar(),
        show_tooltips: false,
        icon_size: if profile.show_edit_mode_stack {
            18.0
        } else {
            16.0
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::editor::workbench) struct ToolbarModelKey {
    context: super::context::Surface,
    width: u32,
    document_tools_revision: u64,
    tool_group_style_revision: u64,
    scene_tool: SceneToolMode,
    edit_mode: SceneEditModeId,
    edit_mode_registry_revision: u64,
    host_command_revision: u64,
    ribbon_category: String,
    camera_drag: Option<&'static str>,
    play_mode: bool,
    runtime_paused: bool,
    runtime_initializing: bool,
}

impl ToolbarModelKey {
    /// 捕获会改变工具栏内容或响应式投影的最小输入集合。
    pub(in crate::editor::workbench) fn capture(rect: Rect, state: &EditorWorkbenchState) -> Self {
        Self {
            context: super::context::Surface::Scene,
            width: rect.width.to_bits(),
            document_tools_revision: state.document_tools_revision,
            tool_group_style_revision: state.command_shelf.style_revision(),
            scene_tool: state.scene_tool,
            edit_mode: state.scene_edit_modes.active().clone(),
            edit_mode_registry_revision: state.scene_edit_mode_registry.revision(),
            host_command_revision: state.host_menu_revision,
            ribbon_category: state.ribbon_category.clone(),
            camera_drag: state.camera_drag,
            play_mode: state.play_mode,
            runtime_paused: state.runtime_paused,
            runtime_initializing: state.runtime_initializing,
        }
    }

    fn matches(&self, rect: Rect, state: &EditorWorkbenchState) -> bool {
        self.document_tools_revision == state.document_tools_revision
            && self.tool_group_style_revision == state.command_shelf.style_revision()
            && self.width == rect.width.to_bits()
            && self.scene_tool == state.scene_tool
            && &self.edit_mode == state.scene_edit_modes.active()
            && self.host_command_revision == state.host_menu_revision
            && self.ribbon_category == state.ribbon_category
            && self.edit_mode_registry_revision == state.scene_edit_mode_registry.revision()
            && self.camera_drag == state.camera_drag
            && self.play_mode == state.play_mode
            && self.runtime_paused == state.runtime_paused
            && self.runtime_initializing == state.runtime_initializing
    }
}

pub(super) fn tooltip(profile: &EditorWorkbenchProfile, text: &'static str) -> String {
    if profile.toolbar_tooltips_are_literal {
        text.to_string()
    } else {
        t(text)
    }
}

pub(super) use super::responsive::{fit, overflow_item};

impl EditorWorkbench {
    pub(super) fn toolbar_items(
        rect: Rect,
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> Vec<ToolbarItem> {
        if profile.compact_shell && !profile.persistent_toolbar() {
            return super::viewport::items(rect, state, profile);
        }
        let mut items = if profile.grouped_toolbar {
            Self::grouped_toolbar_items(rect, state, profile)
        } else {
            Self::standard_toolbar_items(rect, state, profile)
        };
        // 菜单与工具带消费同一宿主命令资格，不新增业务规则或第二份状态。
        let specs = layout::toolbar_buttons_for_width(rect.width, profile);
        for item in &mut items {
            let command = item
                .key
                .strip_prefix("edit_tool/")
                .and_then(|value| value.rsplit_once('|').map(|(_, command)| command))
                .or_else(|| {
                    specs
                        .iter()
                        .find(|spec| spec.key == item.key)
                        .and_then(|spec| spec.command_key)
                });
            if let Some(command) = command
                && let Some(availability) = state
                    .menu_item_states()
                    .find(|value| value.command == command)
            {
                item.disabled |= availability.disabled;
            }
        }
        items
    }

    pub(in crate::editor::workbench) fn toolbar_for_state(
        rect: Rect,
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> Toolbar {
        let mut toolbar = Toolbar::with_config(
            Self::toolbar_items(rect, state, profile),
            if profile.compact_shell && !profile.persistent_toolbar() {
                super::viewport::config()
            } else {
                toolbar_config(rect.height, profile)
            },
        )
        .position(rect.x, rect.y)
        .size(rect.width, rect.height);
        toolbar.update_transform(&Transform2D::identity());
        toolbar
    }

    pub(in crate::editor::workbench) fn presentation_rect_key(rect: Rect) -> [u32; 4] {
        [
            rect.x.to_bits(),
            rect.y.to_bits(),
            rect.width.to_bits(),
            rect.height.to_bits(),
        ]
    }

    pub(in crate::editor::workbench) fn synchronize_toolbar_model(&mut self) {
        let rect = self.presented_toolbar_rect();
        let context = self.toolbar_surface();
        if self.toolbar_model_key.context != context && self.profile.persistent_toolbar() {
            use super::context::Surface;
            self.contextual_hierarchy(matches!(
                context,
                Surface::Scene | Surface::Game | Surface::Tools
            ));
        }
        let rebuild = self.toolbar_model_key.context != context
            || self.read_state(|state| !self.toolbar_model_key.matches(rect, state));
        if rebuild {
            let profile = self.profile;
            let mode_changed = self.read_state(|state| {
                self.toolbar_model_key.edit_mode != *state.scene_edit_modes.active()
            });
            if mode_changed && let Some(resolve) = profile.ribbon_mode_category {
                self.with_state(|state| {
                    if let Some(category) = resolve(state.scene_edit_modes.active())
                        && profile.tool_shelf_menu_keys.contains(&category)
                    {
                        state.ribbon_category = category.into();
                        if let Some(menu) = Self::menu_items_for_state(state, &profile)
                            .iter()
                            .find(|menu| menu.key == category)
                        {
                            state
                                .command_shelf
                                .select_category(Some(menu.label.clone()));
                        }
                    }
                });
            }
            self.with_state(|state| Self::refresh_tool_shelf(state, &profile));
            let (items, key) = self.read_state(|state| {
                let mut key = ToolbarModelKey::capture(rect, state);
                key.context = context;
                let items = if profile.persistent_toolbar() {
                    super::context::items(rect, state, &profile, context)
                } else {
                    Self::toolbar_items(rect, state, &profile)
                };
                (items, key)
            });
            if self.toolbar_model_key.context != context
                || self.toolbar_model_key.document_tools_revision != key.document_tools_revision
            {
                self.toolbar.cancel_pending_activation();
            }
            self.toolbar.set_items(items);
            self.toolbar.config = if profile.compact_shell && !profile.persistent_toolbar() {
                super::viewport::config()
            } else {
                toolbar_config(rect.height, &profile)
            };
            self.sidebar_toolbar.items =
                self.read_state(|state| Self::sidebar_toolbar_items(state, &profile));
            self.toolbar_model_key = key;
            self.toolbar_model_rebuilds = self.toolbar_model_rebuilds.wrapping_add(1);
        }
        let layout_key = Self::presentation_rect_key(rect);
        if self.toolbar_layout_key != layout_key {
            if self.profile.compact_shell {
                self.toolbar.cancel_pending_activation();
            }
            self.toolbar.transform.set_position(rect.x, rect.y);
            self.toolbar.size = (rect.width.max(1.0), rect.height.max(1.0));
            self.toolbar.config.height = rect.height.max(1.0);
            self.toolbar_layout_key = layout_key;
        }
        self.toolbar
            .update_transform(&self.transform.world_transform);
        self.layout_sidebar_toolbar();
    }
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
