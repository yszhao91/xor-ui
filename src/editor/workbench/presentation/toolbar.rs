//! 工作台工具栏的呈现、交互映射与稳定帧同步。

use super::super::*;

#[cfg(test)]
mod availability_tests;
mod camera;
mod context;
mod document_groups;
mod group_styles;
mod grouped;
mod interaction;
pub(super) mod model;
mod play;
mod responsive;
mod ribbon_budget;
mod sidebar;
mod sidebar_tabs;
mod standard;
mod task_ribbon;
mod tooltip;
mod viewport;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn toolbar_key_from_component<'a>(
        rect: Rect,
        profile: &EditorWorkbenchProfile,
        component_key: Option<&'a str>,
    ) -> Option<&'a str> {
        let key = component_key?;
        if key.starts_with("edit_mode/")
            || key.starts_with("camera/drag/")
            || key.starts_with("edit_tool/")
            || key.starts_with("window/workspace/")
            || key.starts_with("ribbon/")
            || matches!(key, "catalog/toggle" | "window_play")
            || key == "window/show/tools"
            || key == "toolbar/overflow"
        {
            return Some(key);
        }
        layout::toolbar_buttons_for_width(rect.width, profile)
            .iter()
            .any(|spec| spec.key == key)
            .then_some(key)
    }

    pub(in crate::editor::workbench) fn toolbar_action_for_key(
        rect: Rect,
        key: &str,
        profile: &EditorWorkbenchProfile,
    ) -> Option<EditorAction> {
        if let Some(mode_id) = key.strip_prefix("edit_mode/") {
            return Some(if mode_id == "pop" {
                EditorAction::PopSceneEditMode
            } else {
                EditorAction::SetSceneEditMode(SceneEditModeId::new(mode_id))
            });
        }
        if let Some((_, command)) = key
            .strip_prefix("edit_tool/")
            .and_then(|value| value.rsplit_once('|'))
        {
            return Some(EditorAction::QueueHostCommand(EditorWorkbenchCommand::new(
                command,
            )));
        }
        match key {
            "play" => Some(EditorAction::TogglePlayMode),
            "pause" => Some(EditorAction::TogglePauseMode),
            "step" => Some(EditorAction::StepRuntime),
            _ => layout::toolbar_buttons_for_width(rect.width, profile)
                .iter()
                .find(|spec| spec.key == key)
                .and_then(|spec| {
                    spec.tool.map(EditorAction::SetSceneTool).or_else(|| {
                        spec.command_key.map(|command| {
                            EditorAction::QueueHostCommand(EditorWorkbenchCommand::new(command))
                        })
                    })
                }),
        }
    }

    pub(in crate::editor::workbench) fn draw_toolbar(
        &mut self,
        ctx: &mut UIRenderContext,
        rect: Rect,
    ) {
        if rect.height <= 0.0 {
            return;
        }
        let colors = theme::editor_colors(&ctx.theme);
        Self::draw_rect(ctx, rect, colors.toolbar);
        Self::draw_rect(
            ctx,
            Rect::new(rect.x, rect.bottom() - 1.0, rect.width, 1.0),
            self.read_state(|state| {
                if state.play_mode {
                    if state.runtime_paused {
                        ctx.theme.colors.warning
                    } else {
                        ctx.theme.colors.success
                    }
                } else {
                    colors.border
                }
            }),
        );
        self.synchronize_toolbar_model();
        self.synchronize_workspace_toolbar();
        Component::render(&mut self.toolbar, ctx);
        self.draw_play_clock(ctx);
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "toolbar/tooltip_wrapping_tests.rs"]
mod tooltip_wrapping_tests;
