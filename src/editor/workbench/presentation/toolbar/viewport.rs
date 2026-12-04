//! 常用工具仅投影原模式、目录、资格与快捷键，复用现有Toolbar和命令入口。
use super::super::super::*;
use crate::{SemanticIcon, ToolbarAppearance, ToolbarGroupStyle, ToolbarItemKind};

pub(super) fn config() -> ToolbarConfig {
    ToolbarConfig {
        height: panels::DOCUMENT_TOOLBAR_HEIGHT,
        padding_x: 4.0,
        gap: 4.0,
        button_height: 28.0,
        show_surface: true,
        appearance: ToolbarAppearance::Grouped,
        icon_size: 16.0,
        keyboard_navigation: true,
        show_tooltips: false,
    }
}

pub(super) fn items(
    rect: Rect,
    state: &EditorWorkbenchState,
    profile: &EditorWorkbenchProfile,
) -> Vec<ToolbarItem> {
    if !panels::document_toolbar_visible(state) {
        return Vec::new();
    }
    let Some(mode) = state
        .scene_edit_mode_registry
        .get(state.scene_edit_modes.active())
    else {
        return Vec::new();
    };
    let mut items = Vec::new();
    let mut group = "";
    for tool in mode
        .contributed_tools()
        .iter()
        .filter(|tool| mode.allows_toolbar_key(tool.key()))
    {
        let id = tool.group_id().unwrap_or(tool.group_label());
        if id != group {
            if !items.is_empty() {
                items.push(ToolbarItem::separator());
            }
            items.push(ToolbarItem::group(
                id,
                tool.group_label(),
                ToolbarGroupStyle::IconsOnly,
            ));
            group = id;
        }
        let original = state
            .command_shelf
            .items()
            .iter()
            .find(|item| item.action_id == tool.command_key());
        let availability = state
            .menu_item_states()
            .find(|item| item.command == tool.command_key());
        let shortcut = original.and_then(|item| item.shortcut.as_deref());
        let hint = shortcut.map_or_else(
            || tool.tooltip_text().to_owned(),
            |key| format!("{} · {key}", tool.tooltip_text()),
        );
        let active = availability.is_some_and(|item| item.checked)
            || profile
                .interaction
                .menu_tool_resolver
                .is_some_and(|resolve| resolve(tool.command_key()) == Some(state.scene_tool));
        items.push(
            ToolbarItem::button(
                format!("ribbon/command/{}", tool.command_key()),
                tool.label(),
                28.0,
            )
            .icon(tool.icon())
            .tooltip(hint)
            .active(active)
            .disabled(availability.is_none_or(|item| item.disabled)),
        );
    }
    // 完整目录始终保留，收起组也能在原工具库中搜索，不切换Files除非用户点此入口。
    items.push(
        ToolbarItem::group("workbench.tools", "工具库", ToolbarGroupStyle::IconsOnly)
            .placement(ToolbarItemPlacement::End),
    );
    items.push(
        ToolbarItem::button("window/show/tools", "工具库", 28.0)
            .icon(SemanticIcon::Tools)
            .tooltip("工具库：查看全部工具、快捷键及未实现原因")
            .placement(ToolbarItemPlacement::End),
    );
    let config = config();
    if let Some(boundary) = Toolbar::group_overflow_boundary(&items, &config, rect.width, 0.0) {
        items = items
            .into_iter()
            .enumerate()
            .filter(|(i, item)| *i < boundary || item.placement == ToolbarItemPlacement::End)
            .map(|(_, item)| item)
            .collect();
        while let Some(index) = items
            .iter()
            .position(|item| item.placement == ToolbarItemPlacement::End)
        {
            if index == 0 || items[index - 1].kind != ToolbarItemKind::Separator {
                break;
            }
            items.remove(index - 1);
        }
    }
    items
}

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn document_toolbar_rect(&self) -> Option<Rect> {
        if self.mode != WorkbenchMode::Main {
            return None;
        }
        let rect = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(key, rect)| (key == "scene").then(|| Self::dock_content_rect(rect)))?;
        self.read_state(|state| panels::document_toolbar_rect(rect, state))
    }

    pub(in crate::editor::workbench) fn draw_document_toolbar(
        &mut self,
        ctx: &mut UIRenderContext,
    ) {
        if self.document_toolbar_rect().is_none() {
            return;
        }
        self.synchronize_toolbar_model();
        Component::render(&mut self.toolbar, ctx);
    }
}

#[cfg(test)]
mod tests;
