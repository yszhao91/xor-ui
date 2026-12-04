//! 工具库消费原菜单与当前模式贡献，通过既有菜单/工具执行入口派发。
use super::super::*;
use crate::navigation::CommandPaletteItem;
#[cfg(test)]
#[path = "tool_shelf/common_projection_tests.rs"]
mod common_projection_tests;
#[cfg(test)]
#[path = "tool_shelf_tests.rs"]
mod tests;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn refresh_tool_shelf(
        state: &mut EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) {
        if let Some((context, items)) = &state.document_tools {
            state.command_shelf.set_items(items.clone());
            state.command_shelf.set_active_commands(Vec::new());
            state.command_shelf.set_context(context);
            return;
        }
        let menus = Self::tool_menus_for_state(state, profile);
        let scoped = Self::tool_menu_scope(state).is_some();
        let mut items = Vec::new();
        for key in profile.tool_shelf_menu_keys {
            if let Some(menu) = menus.iter().find(|menu| menu.key == *key) {
                super::super::picker::catalog::append_menu_commands(
                    &mut items,
                    &menu.label,
                    &menu.key,
                    &menu.children,
                    profile.interaction.shortcuts,
                    state.scene_edit_modes.active().as_str(),
                );
            }
        }
        // 常驻操控工具在窄 Ribbon 收敛时仍能从完整工具库找到，引用原规格 key。
        let mut common_index = 0;
        for spec in profile
            .toolbar_wide
            .iter()
            .filter(|spec| spec.tool.is_some() && !scoped)
        {
            if let Some(resolve) = profile.interaction.menu_tool_resolver
                && let Some(item) = items
                    .iter_mut()
                    .find(|item| resolve(&item.action_id) == spec.tool)
            {
                // 菜单去重只复用动作，不能吞掉常驻操控组的紧凑身份。
                // 草图图元保原菜单分组；下方领域显式贡献仍拥有最终组配置。
                if spec.tool.is_some_and(|tool| !tool.is_sketch_tool()) {
                    item.group_id = Some("workbench.common".into());
                    item.group = t("toolbar.group.common");
                    item.group_style = crate::ToolbarGroupStyle::IconsOnly;
                }
                continue;
            }
            let label = if spec.label.is_empty() {
                spec.tool
                    .map_or_else(String::new, |tool| t(tool.i18n_key()))
            } else if profile.toolbar_tooltips_are_literal {
                spec.label.into()
            } else {
                t(spec.label)
            };
            items.insert(
                common_index,
                CommandPaletteItem::new(format!("shelf/toolbar/{}", spec.key), label)
                    .tool_group(
                        "workbench.common",
                        t("toolbar.group.common"),
                        crate::ToolbarGroupStyle::IconsOnly,
                    )
                    .icon(spec.icon),
            );
            common_index += 1;
        }
        let mode = state
            .scene_edit_mode_registry
            .get(state.scene_edit_modes.active());
        if let Some(mode) = mode {
            super::tool_groups::apply_declared_groups(&mut items, mode);
            for tool in mode.contributed_tools() {
                if items
                    .iter()
                    .any(|item| item.action_id == tool.command_key())
                {
                    continue;
                }
                let group = if tool.group_label().is_empty() {
                    mode.label()
                } else {
                    tool.group_label()
                };
                let disabled = state
                    .menu_item_states()
                    .find(|item| item.command == tool.command_key())
                    .is_some_and(|item| item.disabled);
                let mut item = CommandPaletteItem::new(tool.toolbar_key(), tool.label())
                    .group(group)
                    .icon(tool.icon())
                    .tooltip(tool.tooltip_text())
                    .keywords([tool.tooltip_text()])
                    .disabled(disabled);
                if let Some(id) = tool.group_id() {
                    item = item.tool_group(id, group, tool.group_style());
                }
                items.push(item);
            }
        }
        let mut active = state
            .menu_item_states()
            .filter(|item| item.checked)
            .map(|item| item.command.clone())
            .collect::<Vec<_>>();
        if let Some(resolve) = profile.interaction.menu_tool_resolver {
            active.extend(
                items
                    .iter()
                    .filter(|item| resolve(&item.action_id) == Some(state.scene_tool))
                    .map(|item| item.action_id.clone()),
            );
        }
        active.extend(
            profile
                .toolbar_wide
                .iter()
                .filter(|spec| spec.tool == Some(state.scene_tool))
                .map(|spec| format!("shelf/toolbar/{}", spec.key)),
        );
        state.command_shelf.set_items(items);
        state.command_shelf.set_active_commands(active);
        state.command_shelf.set_context(mode.map_or_else(
            || t("workspace.tools_context"),
            |mode| mode.label().to_string(),
        ));
    }
    fn tool_shelf_rect(&self) -> Option<Rect> {
        self.dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(key, rect)| (key == "tools").then(|| Self::dock_content_rect(rect)))
    }
    pub(in crate::editor::workbench) fn dispatch_tool_shelf_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let Some(rect) = self.tool_shelf_rect() else {
            return EventPropagation::Continue;
        };
        let parent = self.transform.world_transform;
        let profile = self.profile;
        let (result, action) = self.with_state(|state| {
            state.command_shelf.set_bounds(rect);
            state.command_shelf.update_transform(&parent);
            let category = state.command_shelf.selected_category().map(str::to_string);
            let result = Component::handle_event(&mut state.command_shelf, ctx, event);
            let selected = state.command_shelf.selected_category();
            if category.as_deref() != selected
                && let Some(selected) = selected
            {
                let menus = Self::tool_menus_for_state(state, &profile);
                if let Some(menu) = menus.iter().find(|menu| {
                    menu.label == selected
                        && profile.tool_shelf_menu_keys.contains(&menu.key.as_str())
                }) {
                    state.ribbon_category = menu.key.clone();
                }
            }
            (result, state.command_shelf.take_invoked_action())
        });
        self.apply_tool_shelf_action(ctx, action);
        self.synchronize_toolbar_model();
        result
    }
    pub(in crate::editor::workbench) fn consume_tool_shelf_action(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
    ) {
        if self.tool_shelf_rect().is_some() {
            let action = self.with_state(|state| state.command_shelf.take_invoked_action());
            self.apply_tool_shelf_action(ctx, action);
        }
    }
    fn apply_tool_shelf_action(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        action: Option<String>,
    ) {
        if let Some(action) = action {
            if let Some(key) = action.strip_prefix("shelf/toolbar/") {
                self.apply_toolbar_click(ctx, Some(key), Rect::new(0.0, 0.0, 4096.0, 84.0));
            } else if action.starts_with("edit_tool/") {
                self.apply_toolbar_click(ctx, Some(&action), Rect::new(0.0, 0.0, 4096.0, 84.0));
            } else {
                self.apply_menu_result(ctx, Some(action), None);
            }
            self.synchronize_toolbar_model();
        }
    }
    /// 当前真实工具组，供原组菜单与设置页面发现，未复制业务目录。
    pub fn tool_groups(&self) -> Vec<crate::ToolGroupInfo> {
        self.read_state(|state| state.command_shelf.tool_groups())
    }
    /// 返回整组回退图文的真实资格缺口，ID与原设置/贡献组相同。
    pub fn tool_group_fallbacks(&self) -> Vec<(String, crate::ToolbarGroupFallback)> {
        self.read_state(|state| state.command_shelf.group_fallbacks())
    }
    /// 原EditorSettings成功发布后投影组偏好，控件不执行文件写入。
    pub fn set_tool_group_style(
        &mut self,
        id: impl Into<String>,
        style: crate::ToolbarGroupStyle,
    ) -> bool {
        let id = id.into();
        let changed = self.with_state(|state| state.command_shelf.set_group_style(id, style));
        if changed {
            self.synchronize_toolbar_model();
        }
        changed
    }
    /// 原EditorSettings持久化成功后投影完整快照；空快照撤回全部覆盖。
    pub fn set_tool_group_styles(
        &mut self,
        styles: std::collections::BTreeMap<String, crate::ToolbarGroupStyle>,
    ) -> bool {
        let changed = self.with_state(|state| state.command_shelf.set_group_styles(styles));
        if changed {
            self.synchronize_toolbar_model();
        }
        changed
    }
    /// 只提出配置变更意图，等待原设置所有者校验并发布。
    pub fn request_tool_group_style(&self, id: &str, style: crate::ToolbarGroupStyle) -> bool {
        self.with_state(|state| state.command_shelf.request_group_style(id, style))
    }
    pub fn take_tool_group_style_change(&self) -> Option<crate::ToolGroupStyleChange> {
        self.with_state(|state| state.command_shelf.take_group_style_change())
    }
    pub fn tool_group_at(&self, point: Point) -> Option<crate::ToolGroupInfo> {
        self.read_state(|state| state.command_shelf.tool_group_at(point))
    }
}

#[cfg(test)]
#[path = "tool_group_tests.rs"]
mod group_tests;
