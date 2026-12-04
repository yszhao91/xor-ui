//! 状态栏借用当前模式原工具描述；名称、提示和快捷键必须来自同一个匹配项。
use super::*;

pub(super) struct ToolFeedback<'a> {
    pub(super) label: String,
    pub(super) shortcut: String,
    pub(super) hint: &'a str,
}

pub(super) fn for_state<'a>(
    state: &'a EditorWorkbenchState,
    profile: &EditorWorkbenchProfile,
) -> ToolFeedback<'a> {
    let tool = profile.interaction.menu_tool_resolver.and_then(|resolve| {
        state
            .scene_edit_mode_registry
            .get(state.scene_edit_modes.active())?
            .contributed_tools()
            .iter()
            .find(|tool| resolve(tool.command_key()) == Some(state.scene_tool))
    });
    let fallback = || {
        profile
            .scene
            .tool_hint_resolver
            .map_or(profile.scene.status_hint, |resolve| {
                resolve(state.scene_tool)
            })
    };
    ToolFeedback {
        label: tool.filter(|tool| !tool.label().is_empty()).map_or_else(
            || t(state.scene_tool.i18n_key()),
            |tool| tool.label().to_owned(),
        ),
        // 已有模式贡献却未声明绑定时不伪造通用键；无贡献的旧Sketch仍保原回退。
        shortcut: tool.map_or_else(
            || state.scene_tool.shortcut().to_owned(),
            |tool| {
                EditorCommandShortcut::for_command(
                    profile.interaction.shortcuts,
                    tool.command_key(),
                    state.scene_edit_modes.active().as_str(),
                )
                .map(super::super::super::picker::catalog::shortcut_label)
                .unwrap_or_default()
            },
        ),
        hint: tool
            .map(|tool| tool.tooltip_text())
            .filter(|hint| !hint.is_empty())
            .unwrap_or_else(fallback),
    }
}

#[cfg(test)]
mod tests;
