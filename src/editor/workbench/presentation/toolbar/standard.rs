//! 普通编辑器的命令、变换与运行控制分组。
use super::super::super::*;
use super::model::tooltip;
use crate::core::SemanticIcon;

impl EditorWorkbench {
    pub(super) fn standard_toolbar_items(
        rect: Rect,
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> Vec<ToolbarItem> {
        let specs = layout::toolbar_buttons_for_width(rect.width, profile);
        let mut items = Vec::new();
        for spec in specs.iter().filter(|spec| {
            spec.command_key.is_some() && spec.tool.is_none() && spec.key != "fullscreen"
        }) {
            let label = if spec.label.starts_with("editor.") {
                t(spec.label)
            } else {
                spec.label.to_string()
            };
            items.push(
                ToolbarItem::button(spec.key, label, spec.width)
                    .icon(spec.icon)
                    .tooltip(tooltip(profile, spec.tooltip_key)),
            );
        }
        if !items.is_empty() {
            items.push(ToolbarItem::separator());
        }
        items.extend(specs.iter().filter(|spec| spec.tool.is_some()).map(|spec| {
            ToolbarItem::toggle(spec.key, spec.label, spec.width)
                .icon(spec.icon)
                .active(spec.tool.is_some_and(|tool| tool == state.scene_tool))
                .tooltip(tooltip(profile, spec.tooltip_key))
        }));
        // 运行控件固定占位，编辑/运行/暂停切换时按钮和命中位置不跳动。
        let controls = specs
            .iter()
            .filter(|spec| matches!(spec.key, "play" | "pause" | "step" | "fullscreen"))
            .map(|spec| Self::runtime_toolbar_item(spec, state, profile))
            .collect::<Vec<_>>();
        if !controls.is_empty() {
            items.push(ToolbarItem::separator().placement(ToolbarItemPlacement::End));
            items.extend(controls);
        }
        // 仅空间充裕时展开名称；容量不足保留原紧凑投影，不移除任何运行入口。
        if rect.width >= 980.0 {
            let mut expanded = items.clone();
            for spec in specs.iter().filter(|spec| spec.label.is_empty()) {
                let Some(item) = expanded.iter_mut().find(|item| item.key == spec.key) else {
                    continue;
                };
                if let Some(tool) = spec.tool {
                    item.label = t(tool.i18n_key());
                } else {
                    let key = match spec.key {
                        "play" if state.runtime_initializing => "editor.runtime_initializing",
                        "play" if state.play_mode => "workbench.runtime.stop",
                        "play" => "workbench.runtime.play",
                        "pause" if state.runtime_paused => "workbench.runtime.resume",
                        "pause" => "workbench.runtime.pause",
                        "step" => "workbench.runtime.step",
                        _ => continue,
                    };
                    item.label = t(key);
                }
                // 同一宽窗中运行、停止、暂停、继续均占相同宽度，命中区不跳动。
                item.width = item.width.max(88.0);
            }
            let required = 16.0
                + expanded
                    .iter()
                    .map(|item| {
                        if item.kind == crate::general::ToolbarItemKind::Separator {
                            1.0
                        } else {
                            item.width
                        }
                    })
                    .sum::<f32>()
                + 4.0 * expanded.len().saturating_sub(1) as f32;
            if required <= rect.width {
                items = expanded;
            }
        }
        if !profile.persistent_toolbar() {
            Self::append_workspace_toolbar(&mut items, rect.width);
        }
        items
    }

    /// 运行控制的图标、文案和可用态必须来自同一份宿主状态。
    pub(super) fn runtime_toolbar_item(
        control: &ToolbarButtonSpec,
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> ToolbarItem {
        let active = match control.key {
            "play" => state.play_mode,
            "pause" => state.runtime_paused,
            _ => false,
        };
        let (icon, title) = match control.key {
            "play" if state.runtime_initializing => {
                (SemanticIcon::Stop, t("editor.cancel_runtime_initializing"))
            }
            "play" if state.play_mode => (SemanticIcon::Stop, t("editor.tooltip_stop")),
            "pause" if state.runtime_paused => (SemanticIcon::Play, t("editor.tooltip_resume")),
            _ => (control.icon, tooltip(profile, control.tooltip_key)),
        };
        let label = if control.label.starts_with("editor.") {
            t(control.label)
        } else {
            control.label.into()
        };
        ToolbarItem::toggle(control.key, label, control.width)
            .icon(icon)
            .active(active)
            .tooltip(title)
            .disabled(
                (state.runtime_initializing && control.key != "play")
                    || (control.key == "pause" && !state.play_mode)
                    || (control.key == "step" && (!state.play_mode || !state.runtime_paused)),
            )
            .placement(ToolbarItemPlacement::End)
    }
}
