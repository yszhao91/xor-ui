//! 分组工具带保留宿主编辑上下文和返回路径。
use super::super::super::*;
use super::model::{fit, overflow_item, tooltip};
use crate::core::SemanticIcon;

impl EditorWorkbench {
    pub(super) fn grouped_toolbar_items(
        rect: Rect,
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> Vec<ToolbarItem> {
        if !profile.tool_shelf_menu_keys.is_empty() {
            return Self::task_ribbon_items(rect, state, profile);
        }
        let mut items = Vec::new();
        if profile.show_edit_mode_stack {
            let mode_stack = state.scene_edit_modes.snapshot();
            for (index, mode_id) in mode_stack.iter().enumerate() {
                let Some(mode) = state.scene_edit_mode_registry.get(mode_id) else {
                    continue;
                };
                let active = index + 1 == mode_stack.len();
                let label = if index == 0 {
                    mode.label().to_string()
                } else {
                    format!(">  {}", mode.label())
                };
                let width = (label.chars().count() as f32 * 12.0 + 34.0).clamp(62.0, 122.0);
                let item = if active {
                    ToolbarItem::toggle(mode.toolbar_key(), label, width).active(true)
                } else {
                    ToolbarItem::button(mode.toolbar_key(), label, width)
                };
                items.push(
                    item.icon(mode.icon())
                        .tooltip(mode.label())
                        .placement(ToolbarItemPlacement::ContextStart),
                );
            }
            if state.scene_edit_modes.depth() > 1 {
                let current = state
                    .scene_edit_mode_registry
                    .get(state.scene_edit_modes.active())
                    .map(|mode| mode.label())
                    .unwrap_or_default();
                let parent = mode_stack
                    .get(mode_stack.len().saturating_sub(2))
                    .and_then(|mode_id| state.scene_edit_mode_registry.get(mode_id))
                    .map(|mode| mode.label())
                    .unwrap_or_default();
                let tooltip = format!(
                    "{}: {} -> {}",
                    profile.edit_mode_pop_tooltip, current, parent
                );
                items.push(
                    ToolbarItem::button("edit_mode/pop", profile.edit_mode_pop_label, 92.0)
                        .icon(SemanticIcon::Back)
                        .tooltip(tooltip)
                        .placement(ToolbarItemPlacement::ContextEnd),
                );
            }
        }
        let mut active_group = "";
        for spec in layout::toolbar_buttons_for_width(rect.width, profile)
            .iter()
            .filter(|spec| {
                (!profile.show_edit_mode_stack
                    || state
                        .scene_edit_mode_registry
                        .get(state.scene_edit_modes.active())
                        .is_some_and(|mode| mode.allows_toolbar_key(spec.key)))
                    && !matches!(spec.key, "play" | "pause" | "step")
            })
        {
            let group = profile
                .toolbar_group
                .map_or("", |resolve| resolve(spec.key));
            if !group.is_empty() && group != active_group {
                if !active_group.is_empty() {
                    items.push(ToolbarItem::separator());
                }
                items.push(ToolbarItem::group_label(
                    if profile.toolbar_tooltips_are_literal {
                        group.into()
                    } else {
                        t(group)
                    },
                    34.0,
                ));
                active_group = group;
            }
            let label = if spec.label.is_empty()
                && let Some(tool) = spec.tool
            {
                t(tool.i18n_key())
            } else if !profile.toolbar_tooltips_are_literal {
                t(spec.label)
            } else {
                spec.label.to_string()
            };
            let width = if !profile.show_edit_mode_stack && !label.is_empty() {
                spec.width.max(88.0)
            } else {
                spec.width
            };
            let item = if spec.tool.is_some() {
                ToolbarItem::toggle(spec.key, label, width)
                    .active(spec.tool.is_some_and(|tool| tool == state.scene_tool))
            } else {
                ToolbarItem::button(spec.key, label, width)
            };
            let icon = profile
                .toolbar_icon
                .map_or(spec.icon, |resolve| resolve(spec.key, spec.icon));
            items.push(item.icon(icon).tooltip(tooltip(profile, spec.tooltip_key)));
        }
        let controls = layout::toolbar_buttons_for_width(rect.width, profile)
            .iter()
            .filter(|spec| matches!(spec.key, "play" | "pause" | "step"))
            .collect::<Vec<_>>();
        if !controls.is_empty() {
            items.push(
                ToolbarItem::group_label(t("toolbar.group.runtime"), 34.0)
                    .placement(ToolbarItemPlacement::End),
            );
            for spec in controls {
                let mut item = Self::runtime_toolbar_item(spec, state, profile);
                item.label = t(match spec.key {
                    "play" if state.play_mode => "workbench.runtime.stop",
                    "play" => "workbench.runtime.play",
                    "pause" if state.runtime_paused => "workbench.runtime.resume",
                    "pause" => "workbench.runtime.pause",
                    _ => "workbench.runtime.step",
                });
                item.width = 80.0;
                items.push(item);
            }
        }
        if let Some(mode) = state
            .scene_edit_mode_registry
            .get(state.scene_edit_modes.active())
            .filter(|mode| !mode.contributed_tools().is_empty())
        {
            items.push(ToolbarItem::separator());
            let mut group = "";
            for tool in mode.contributed_tools() {
                let label = if tool.group_label().is_empty() {
                    mode.label()
                } else {
                    tool.group_label()
                };
                if label != group {
                    if !group.is_empty() {
                        items.push(ToolbarItem::separator());
                    }
                    items.push(ToolbarItem::group_label(label, 34.0));
                    group = label;
                }
                items.push(
                    ToolbarItem::button(tool.toolbar_key(), tool.label(), tool.width_value())
                        .icon(tool.icon())
                        .tooltip(tool.tooltip_text()),
                );
            }
        }
        if profile.toolbar_overflow_always_visible {
            items.push(overflow_item(profile));
        }
        if profile.interaction.runtime_controls {
            Self::append_workspace_toolbar(&mut items, rect.width);
        }
        fit(items, rect.width, profile)
    }
}
