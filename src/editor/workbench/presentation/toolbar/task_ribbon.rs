//! 任务式 Ribbon：分类标签、常用动作、工具族与上下文返回共用原执行协议。
use super::super::super::*;
use super::group_styles;
use super::model::{fit, overflow_item, tooltip};

impl EditorWorkbench {
    pub(super) fn task_ribbon_items(
        rect: Rect,
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> Vec<ToolbarItem> {
        if let Some((_, commands)) = &state.document_tools {
            return super::document_groups::document_items(commands, rect, state, profile);
        }
        let menus = Self::tool_menus_for_state(state, profile);
        // 旧类别越界时只读回退到首个适用类别；不写第二份分类状态。
        let category = menus
            .iter()
            .find(|menu| menu.key == state.ribbon_category)
            .or_else(|| menus.first());
        let mut items = Vec::new();
        for key in profile.tool_shelf_menu_keys {
            let Some(menu) = menus.iter().find(|menu| menu.key == *key) else {
                continue;
            };
            if rect.width < 800.0 && category.is_none_or(|menu| menu.key != *key) {
                continue;
            }
            items.push(
                ToolbarItem::toggle(format!("ribbon/category/{key}"), &menu.label, 72.0)
                    .active(category.is_some_and(|menu| menu.key == *key))
                    .placement(ToolbarItemPlacement::ContextStart)
                    .tooltip(&menu.label),
            );
        }
        let mode = state
            .scene_edit_mode_registry
            .get(state.scene_edit_modes.active());
        if profile.show_edit_mode_stack && state.scene_edit_modes.depth() > 1 {
            if let Some(mode) = mode {
                items.push(
                    ToolbarItem::group_label(mode.label(), 100.0)
                        .placement(ToolbarItemPlacement::ContextEnd),
                );
            }
            items.push(
                ToolbarItem::button("edit_mode/pop", profile.edit_mode_pop_label, 104.0)
                    .icon(crate::SemanticIcon::Back)
                    .tooltip(profile.edit_mode_pop_tooltip)
                    .placement(ToolbarItemPlacement::ContextEnd),
            );
        }
        items.push(group_styles::named(
            "workbench.common",
            t("toolbar.group.common"),
            crate::ToolbarGroupStyle::IconsOnly,
            state,
        ));
        for spec in profile
            .toolbar_wide
            .iter()
            .filter(|spec| {
                matches!(
                    spec.key,
                    "save" | "undo" | "redo" | "select" | "move" | "rotate" | "scale"
                )
            })
            .filter(|spec| {
                !(spec.tool.is_some()
                    && mode.is_some_and(|mode| mode.has_capability("operation.parameters")))
            })
            .filter(|spec| {
                !mode.is_some_and(|mode| {
                    mode.contributed_tools().iter().any(|tool| {
                        spec.command_key == Some(tool.command_key())
                            || spec.tool.is_some_and(|scene_tool| {
                                profile
                                    .interaction
                                    .menu_tool_resolver
                                    .is_some_and(|resolve| {
                                        resolve(tool.command_key()) == Some(scene_tool)
                                    })
                            })
                    })
                })
            })
        {
            let label = if spec.label.is_empty() {
                spec.tool
                    .map_or_else(String::new, |tool| t(tool.i18n_key()))
            } else if profile.toolbar_tooltips_are_literal {
                spec.label.into()
            } else {
                t(spec.label)
            };
            let item = if let Some(tool) = spec.tool {
                ToolbarItem::toggle(spec.key, label, 54.0).active(tool == state.scene_tool)
            } else {
                ToolbarItem::button(spec.key, label, 54.0)
            };
            let disabled = spec.command_key.is_some_and(|key| {
                state
                    .menu_item_states()
                    .any(|item| item.command == key && item.disabled)
            });
            items.push(
                item.icon(spec.icon)
                    .tooltip(tooltip(profile, spec.tooltip_key))
                    .disabled(disabled),
            );
        }
        // 临时参数操作由其模式贡献确认/取消，不混入上一个任务类别的建模按钮。
        if !mode.is_some_and(|mode| mode.has_capability("operation.parameters"))
            && let Some(menu) = category
        {
            let mut commands = Vec::new();
            super::super::super::picker::catalog::append_menu_commands(
                &mut commands,
                &menu.label,
                &menu.key,
                &menu.children,
                profile.interaction.shortcuts,
                state.scene_edit_modes.active().as_str(),
            );
            if let Some(mode) = mode {
                super::super::tool_groups::apply_declared_groups(&mut commands, mode);
            }
            let styles = group_styles::defaults(&commands);
            let mut group = String::new();
            for command in commands {
                let group_id = command.group_key();
                if group_id != group {
                    items.push(ToolbarItem::separator());
                    items.push(group_styles::header(&command, &styles, state));
                    group = group_id;
                }
                let active = state
                    .menu_item_states()
                    .any(|item| item.command == command.action_id && item.checked)
                    || profile
                        .interaction
                        .menu_tool_resolver
                        .is_some_and(|resolve| {
                            resolve(&command.action_id) == Some(state.scene_tool)
                        });
                let key = format!("ribbon/command/{}", command.action_id);
                let mut title = command.tooltip_text().to_owned();
                if let Some(shortcut) = command.shortcut {
                    title.push_str(&format!(" · {shortcut}"));
                }
                // 普通 Ribbon 文案使用短标题；完整提示仍来自同一菜单命令。
                let label = command
                    .label
                    .split(['（', '：'])
                    .next()
                    .unwrap_or(&command.label)
                    .trim();
                let mut item = ToolbarItem::toggle(key, label, 68.0)
                    .active(active)
                    .disabled(command.disabled)
                    .tooltip(title);
                if let Some(icon) = command.icon {
                    item = item.icon(icon);
                }
                items.push(item);
            }
        }
        if let Some(mode) = mode {
            let mut group = String::new();
            for tool in mode.contributed_tools() {
                if items
                    .iter()
                    .any(|item| item.key == format!("ribbon/command/{}", tool.command_key()))
                {
                    continue;
                }
                let label = if tool.group_label().is_empty() {
                    mode.label()
                } else {
                    tool.group_label()
                };
                let id = tool
                    .group_id()
                    .map_or_else(|| format!("legacy:{label}"), str::to_owned);
                if group != id {
                    items.push(ToolbarItem::separator());
                    items.push(group_styles::named(
                        &id,
                        label.into(),
                        tool.group_style(),
                        state,
                    ));
                    group = id;
                }
                items.push(
                    ToolbarItem::toggle(tool.toolbar_key(), tool.label(), 68.0)
                        .active(
                            profile
                                .interaction
                                .menu_tool_resolver
                                .is_some_and(|resolve| {
                                    resolve(tool.command_key()) == Some(state.scene_tool)
                                }),
                        )
                        .icon(tool.icon())
                        .tooltip(tool.tooltip_text())
                        .disabled(
                            state
                                .menu_item_states()
                                .any(|item| item.command == tool.command_key() && item.disabled),
                        ),
                );
            }
        }
        items.push(
            ToolbarItem::button("window/show/tools", t("workspace.tools"), 60.0)
                .icon(crate::SemanticIcon::CommandPalette)
                .placement(ToolbarItemPlacement::End)
                .tooltip(t("workspace.tool_search")),
        );
        items.push(overflow_item(profile));
        let controls = profile
            .toolbar_wide
            .iter()
            .filter(|spec| matches!(spec.key, "play" | "pause" | "step"))
            .collect::<Vec<_>>();
        if !controls.is_empty() {
            items.push(
                group_styles::named(
                    "workbench.runtime",
                    t("toolbar.group.runtime"),
                    crate::ToolbarGroupStyle::IconsOnly,
                    state,
                )
                .placement(ToolbarItemPlacement::End),
            );
        }
        for spec in controls {
            let mut item = Self::runtime_toolbar_item(spec, state, profile);
            item.label = t(match spec.key {
                "play" if state.play_mode => "workbench.runtime.stop",
                "play" => "workbench.runtime.play",
                "pause" if state.runtime_paused => "workbench.runtime.resume",
                "pause" => "workbench.runtime.pause",
                _ => "workbench.runtime.step",
            });
            item.width = 54.0;
            items.push(item);
        }
        Toolbar::project_group_widths(&mut items);
        items = super::ribbon_budget::fit_groups(items, rect.width, profile);
        fit(items, rect.width, profile)
    }
}
