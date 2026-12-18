//! 从当前停靠页和宿主已发布的命令投影单行工具栏。文件类型与操作资格由宿主提供。
use super::super::super::*;
use crate::{SemanticIcon, ToolbarItemKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::editor::workbench) enum Surface {
    Scene,
    Game,
    Document,
    Resource,
    Project,
    Tools,
}

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn toolbar_surface(&self) -> Surface {
        if !self.profile.persistent_toolbar() {
            return Surface::Scene;
        }
        let tabs = self.dock_layout.get_active_tab_rects();
        self.read_state(|s| {
            if s.document_tools.is_some() {
                return Surface::Document;
            }
            let visible = |key: &str| tabs.iter().any(|(id, _)| id == key);
            let scene = visible("scene")
                || tabs
                    .iter()
                    .any(|(id, _)| id.starts_with(document_tabs::PREFIX));
            if !scene && visible("game") {
                return Surface::Game;
            }
            if !scene
                && tabs
                    .iter()
                    .any(|(id, _)| id.starts_with(resource_documents::PREFIX))
            {
                return Surface::Resource;
            }
            if s.project_browser.enabled && !s.project_browser.scene_active {
                return Surface::Project;
            }
            if !s.document_menu_states.is_empty()
                || s.scene_edit_mode_registry
                    .get(s.scene_edit_modes.active())
                    .is_some_and(|mode| {
                        mode.has_capability(crate::SceneEditCapability::VIEWPORT_TOOLBAR)
                    })
            {
                return Surface::Tools;
            }
            Surface::Scene
        })
    }
}

fn command(id: &str, label: &str, icon: SemanticIcon, width: f32) -> ToolbarItem {
    ToolbarItem::button(format!("ribbon/command/{id}"), label, width)
        .icon(icon)
        .tooltip(label)
}

fn contributed(items: &mut Vec<ToolbarItem>, state: &EditorWorkbenchState) {
    if let Some((_, actions)) = &state.document_tools {
        let mut last = String::new();
        for action in actions {
            let group = action.group_key();
            if !last.is_empty() && last != group {
                items.push(ToolbarItem::separator());
            }
            last = group;
            let hint = action.shortcut.as_ref().map_or_else(
                || action.label.clone(),
                |key| format!("{} · {key}", action.label),
            );
            let mut button = ToolbarItem::button(
                format!("ribbon/command/{}", action.action_id),
                &action.label,
                // 图标、两侧内距及按中西文字宽预留的标题。超长名称仍可通过提示查看。
                (44.0
                    + action
                        .label
                        .chars()
                        .map(|c| if c.is_ascii() { 8.0 } else { 14.0 })
                        .sum::<f32>())
                .min(168.),
            )
            .disabled(action.disabled)
            .tooltip(hint);
            if let Some(icon) = action.icon {
                button = button.icon(icon);
            }
            items.push(button);
        }
    }
}

/// 保留右侧运行组，窄窗收为图标，再把低频操作收入已有命令面板。
pub(super) fn items(
    rect: Rect,
    state: &EditorWorkbenchState,
    profile: &EditorWorkbenchProfile,
    surface: Surface,
) -> Vec<ToolbarItem> {
    let all = EditorWorkbench::toolbar_items(rect, state, profile);
    let (mut runtime, mut tools): (Vec<_>, Vec<_>) = all
        .into_iter()
        .partition(|i| i.placement == ToolbarItemPlacement::End);
    let mut items = Vec::new();
    let en = crate::current_language() == crate::Language::En;
    let label = |zh, en_text| if en { en_text } else { zh };
    match surface {
        Surface::Document => contributed(&mut items, state),
        Surface::Tools => {
            items.push(command(
                "document/save",
                label("保存", "Save"),
                SemanticIcon::Save,
                68.,
            ));
            for (id, title, icon) in [
                ("edit/undo", label("撤销", "Undo"), SemanticIcon::Undo),
                ("edit/redo", label("重做", "Redo"), SemanticIcon::Redo),
            ] {
                items.push(command(id, title, icon, 66.));
            }
            if let Some(mode) = state
                .scene_edit_mode_registry
                .get(state.scene_edit_modes.active())
            {
                for tool in mode
                    .contributed_tools()
                    .iter()
                    .filter(|v| mode.allows_toolbar_key(v.key()))
                {
                    if state
                        .menu_item_states()
                        .any(|a| a.command == tool.command_key())
                    {
                        items.push(
                            command(tool.command_key(), tool.label(), tool.icon(), 30.)
                                .tooltip(tool.tooltip_text()),
                        );
                    }
                }
            }
            items.push(
                ToolbarItem::button("window/show/tools", label("工具库", "Tools"), 82.)
                    .icon(SemanticIcon::Tools),
            );
        }
        Surface::Game => {
            tools.retain(|i| matches!(i.key.as_str(), "manual" | "home" | "top" | "front" | "iso"));
            items.extend(tools);
            items.push(ToolbarItem::separator());
            items.push(command(
                "diagnostics/fps",
                label("帧率", "FPS"),
                SemanticIcon::Performance,
                64.,
            ));
        }
        Surface::Project | Surface::Resource => {
            items.push(command(
                "file/open_document",
                label("打开文件", "Open file"),
                SemanticIcon::Open,
                94.,
            ));
            items.push(command(
                "window/project",
                label("资源库", "Assets"),
                SemanticIcon::ResourceLibrary,
                84.,
            ));
            items.push(command(
                "window/inspector",
                label("属性", "Inspector"),
                SemanticIcon::Inspector,
                89.,
            ));
        }
        Surface::Scene => {
            for action in tools {
                if matches!(action.key.as_str(), "snap_settings" | "home") {
                    items.push(ToolbarItem::separator());
                }
                items.push(action);
            }
            items.push(ToolbarItem::separator());
            items.push(command(
                "diagnostics/fps",
                label("帧率", "FPS"),
                SemanticIcon::Performance,
                64.,
            ));
        }
    }
    if !matches!(surface, Surface::Scene | Surface::Game)
        && !state.play_mode
        && !state.runtime_initializing
    {
        runtime.clear();
    }
    for item in items.iter_mut().chain(runtime.iter_mut()) {
        if let Some(id) = item.key.strip_prefix("ribbon/command/")
            && let Some(s) = state.menu_item_states().find(|s| s.command == id)
        {
            item.disabled |= s.disabled;
            item.active |= s.checked;
        }
        if item.kind != ToolbarItemKind::Separator && surface != Surface::Document {
            item.width = item.width.min(
                if en || item.key == "select" || item.label.chars().count() > 3 {
                    94.
                } else {
                    72.
                },
            );
        }
    }
    let cost = |i: &ToolbarItem| {
        if i.kind == ToolbarItemKind::Separator {
            7.
        } else {
            i.width + 2.
        }
    };
    let width = rect.width - 20.;
    if items.iter().chain(&runtime).map(cost).sum::<f32>() > width {
        for i in items
            .iter_mut()
            .chain(runtime.iter_mut())
            .filter(|i| i.icon.is_some())
        {
            if i.tooltip.is_none() {
                i.tooltip = Some(i.label.clone());
            }
            i.width = 29.;
            i.label.clear();
        }
    }
    let mut room = width - runtime.iter().map(cost).sum::<f32>();
    if items.iter().map(cost).sum::<f32>() > room {
        let more = super::responsive::overflow_item(profile);
        room -= cost(&more);
        items.retain(|i| {
            room -= cost(i);
            room >= 0.
        });
        items.push(more);
    }
    items.extend(runtime);
    items
}

#[cfg(test)]
mod tests;
