//! 编辑器状态栏的持久模型与稳定帧同步。

use super::super::*;
mod guidance;
mod text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::editor::workbench) struct StatusModelKey {
    text_revision: u64,
    document_tools_revision: u64,
    scene_name: String,
    scene_modified: bool,
    scene_tool: SceneToolMode,
    camera_drag: Option<&'static str>,
    inline_play: bool,
    play_mode: bool,
    runtime_paused: bool,
    runtime_initializing: bool,
    host_metrics: Vec<(String, String, String)>,
    selection_count: usize,
    edit_mode: SceneEditModeId,
    edit_mode_registry_revision: u64,
}

impl StatusModelKey {
    /// 捕获会改变状态栏文本或条目结构的最小状态集合。
    pub(in crate::editor::workbench) fn capture(state: &EditorWorkbenchState) -> Self {
        Self {
            text_revision: state.text_status_revision,
            document_tools_revision: state.document_tools_revision,
            scene_name: state.scene_name.clone(),
            scene_modified: state.scene_modified,
            scene_tool: state.scene_tool,
            camera_drag: state.camera_drag,
            inline_play: state.inline_play,
            play_mode: state.play_mode,
            runtime_paused: state.runtime_paused,
            runtime_initializing: state.runtime_initializing,
            host_metrics: state.host_status_metrics.clone(),
            selection_count: state.selected_entity_ids.len(),
            edit_mode: state.scene_edit_modes.active().clone(),
            edit_mode_registry_revision: state.scene_edit_mode_registry.revision(),
        }
    }

    fn matches(&self, state: &EditorWorkbenchState) -> bool {
        self.text_revision == state.text_status_revision
            && self.document_tools_revision == state.document_tools_revision
            && self.scene_name == state.scene_name
            && self.scene_modified == state.scene_modified
            && self.scene_tool == state.scene_tool
            && self.camera_drag == state.camera_drag
            && self.inline_play == state.inline_play
            && self.play_mode == state.play_mode
            && self.runtime_paused == state.runtime_paused
            && self.runtime_initializing == state.runtime_initializing
            && self.host_metrics == state.host_status_metrics
            && self.selection_count == state.selected_entity_ids.len()
            && &self.edit_mode == state.scene_edit_modes.active()
            && self.edit_mode_registry_revision == state.scene_edit_mode_registry.revision()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::editor::workbench) struct StatusStyleKey([[u32; 4]; 8]);

impl EditorWorkbench {
    fn status_items(
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> Vec<StatusBarItem> {
        if let Some(items) = text::items(state) {
            return items;
        }
        let mode = if profile.interaction.runtime_controls && state.runtime_initializing {
            t("editor.runtime_initializing")
        } else if profile.interaction.runtime_controls && state.runtime_paused {
            t("editor.paused")
        } else if profile.interaction.runtime_controls && state.play_mode {
            t("editor.playing")
        } else {
            profile.status.idle_mode_label.to_string()
        };
        let scene_status = if state.scene_modified {
            format!("{} *", state.scene_name)
        } else {
            state.scene_name.clone()
        };
        let ready = if state.scene_modified {
            StatusBarItem::text("ready", t("workbench.status.unsaved"))
                .tone(StatusBarItemTone::Warning)
        } else {
            StatusBarItem::text("ready", t("editor.ready")).tone(StatusBarItemTone::Success)
        };
        let feedback = guidance::for_state(state, profile);
        let en = crate::current_language() == crate::Language::En;
        let tool_status = if state.inline_play {
            if en {
                "F5 to stop".into()
            } else {
                "F5 结束运行".into()
            }
        } else if let Some(tool) = state.camera_drag {
            match (tool, en) {
                ("camera/drag/orbit", false) => "左键环绕 · 中键平移 · 滚轮缩放",
                ("camera/drag/pan", false) => "左键平移 · Alt + 左键环绕",
                ("camera/drag/dolly", false) => "左键上下拖动推拉",
                ("camera/drag/orbit", true) => "Drag to orbit · MMB pan · Wheel zoom",
                ("camera/drag/pan", true) => "Drag to pan · Alt + LMB orbit",
                (_, true) => "Drag vertically to dolly",
                _ => "相机",
            }
            .into()
        } else if feedback.shortcut.is_empty() {
            feedback.label
        } else {
            format!("{} ({})", feedback.label, feedback.shortcut)
        };
        let mut items = vec![
            ready,
            StatusBarItem::metric("scene", profile.status.scene_metric_label, scene_status)
                .min_visible_width(560.0),
            StatusBarItem::metric("tool", profile.status.tool_metric_label, tool_status)
                .tone(StatusBarItemTone::Accent),
        ];
        // 领域指标先于操作指导，并保持普通文本层次，避免整栏都像活动工具。
        items.extend(state.host_status_metrics.iter().map(|(id, label, value)| {
            StatusBarItem::metric(id.clone(), label.clone(), value.clone()).min_visible_width(760.0)
        }));
        if !feedback.hint.is_empty() {
            items.push(
                StatusBarItem::text("guidance", feedback.hint)
                    .tone(StatusBarItemTone::Muted)
                    .min_visible_width(1180.0),
            );
        }
        if profile.persistent_toolbar() && !state.inline_play && state.project_browser.scene_active
        {
            items.push(
                StatusBarItem::text(
                    "camera.navigation",
                    if en {
                        "RMB + WASD · Q/E · Shift"
                    } else {
                        "右键 + WASD 飞行 · Q/E 升降 · Shift 加速"
                    },
                )
                .tone(StatusBarItemTone::Muted)
                .min_visible_width(1120.),
            );
        }
        items.extend([
            StatusBarItem::metric(
                "selection",
                t("workbench.status.selected"),
                state.selected_entity_ids.len().to_string(),
            )
            .placement(StatusBarItemPlacement::Right)
            .tone(StatusBarItemTone::Muted)
            .min_visible_width(760.0),
            StatusBarItem::text("mode", mode)
                .placement(StatusBarItemPlacement::Right)
                .min_visible_width(560.0),
        ]);
        items
    }

    pub(in crate::editor::workbench) fn status_bar_for_state(
        rect: Rect,
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> StatusBar {
        StatusBar::new(Self::status_items(state, profile))
            .position(rect.x, rect.y)
            .size(rect.width, rect.height)
    }

    pub(in crate::editor::workbench) fn synchronize_status_model(&mut self) {
        let rect = self.status_bar_rect();
        let rebuild = self.read_state(|state| !self.status_model_key.matches(state));
        if rebuild {
            let profile = self.profile;
            let (items, key) = self.read_state(|state| {
                (
                    Self::status_items(state, &profile),
                    StatusModelKey::capture(state),
                )
            });
            self.status_bar.items = items;
            self.status_model_key = key;
            self.status_model_rebuilds = self.status_model_rebuilds.wrapping_add(1);
        }
        let layout_key = Self::presentation_rect_key(rect);
        if self.status_layout_key != layout_key {
            self.status_bar.transform.set_position(rect.x, rect.y);
            self.status_bar.size = (rect.width.max(1.0), rect.height.max(1.0));
            self.status_bar.config.height = rect.height.max(1.0);
            self.status_layout_key = layout_key;
        }
        self.status_bar
            .update_transform(&self.transform.world_transform);
    }

    fn synchronize_status_style(&mut self, ctx: &UIRenderContext) {
        let colors = theme::editor_colors(&ctx.theme);
        let key = StatusStyleKey([
            color_key(colors.status_bar),
            color_key(colors.border),
            color_key(colors.hover_surface),
            color_key(colors.active_surface),
            color_key(colors.muted_text),
            color_key(colors.subtle_text),
            color_key(colors.accent),
            color_key(ctx.theme.colors.success),
        ]);
        if self.status_style_key == Some(key) {
            return;
        }
        self.status_bar.config.style = StyleProps::new()
            .background(colors.status_bar)
            .padding_x(12.0);
        self.status_bar.config.border_style = StyleProps::new().background(colors.border);
        self.status_bar.config.separator_style = StyleProps::new().background(colors.border);
        self.status_bar.config.hover_style = StyleProps::new()
            .background(colors.hover_surface)
            .border_radius(4.0);
        self.status_bar.config.active_style = StyleProps::new()
            .background(colors.active_surface)
            .border_radius(4.0);
        self.status_bar.config.text_style =
            StyleProps::new().color(colors.muted_text).font_size(12.0);
        self.status_bar.config.muted_text_style = StyleProps::new().color(colors.subtle_text);
        self.status_bar.config.accent_text_style = StyleProps::new().color(colors.accent);
        self.status_bar.config.success_text_style =
            StyleProps::new().color(ctx.theme.colors.success);
        self.status_style_key = Some(key);
    }

    pub(in crate::editor::workbench) fn draw_status_bar(
        &mut self,
        ctx: &mut UIRenderContext,
        _rect: Rect,
    ) {
        self.synchronize_status_model();
        self.synchronize_status_style(ctx);
        Component::render(&mut self.status_bar, ctx);
    }
}

fn color_key(color: [f32; 4]) -> [u32; 4] {
    color.map(f32::to_bits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_count_projects_real_state_and_rebuilds_only_when_count_changes() {
        let mut workbench = EditorWorkbench::new(1280.0, 800.0);
        let initial_count = workbench.status_model_rebuilds;
        workbench.with_state(|state| state.selected_entity_ids = vec!["a".into(), "b".into()]);
        workbench.synchronize_status_model();
        let selection = workbench
            .status_bar
            .items
            .iter()
            .find(|item| item.key == "selection")
            .unwrap();
        assert_eq!(selection.value.as_deref(), Some("2"));
        assert!(
            workbench
                .status_bar
                .items
                .iter()
                .all(|item| item.key != "redraw")
        );
        assert_eq!(workbench.status_model_rebuilds, initial_count + 1);
        workbench.with_state(|state| state.selected_entity_ids = vec!["c".into(), "d".into()]);
        workbench.synchronize_status_model();
        assert_eq!(workbench.status_model_rebuilds, initial_count + 1);
    }

    #[test]
    fn stable_status_sync_reuses_items_and_change_rebuilds_once() {
        let mut workbench = EditorWorkbench::new(1280.0, 800.0);
        let initial_count = workbench.status_model_rebuilds;
        let initial_items = workbench.status_bar.items.as_ptr();
        workbench.synchronize_status_model();
        workbench.synchronize_status_model();
        assert_eq!(workbench.status_model_rebuilds, initial_count);
        assert_eq!(workbench.status_bar.items.as_ptr(), initial_items);
        workbench.with_state(|state| state.scene_modified = true);
        workbench.synchronize_status_model();
        assert_eq!(workbench.status_model_rebuilds, initial_count + 1);
        workbench.synchronize_status_model();
        assert_eq!(workbench.status_model_rebuilds, initial_count + 1);
    }
}
