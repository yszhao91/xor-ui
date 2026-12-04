//! 顶部菜单模型和动态最近文档项。

use super::super::*;
use crate::SemanticIcon;

#[path = "menu/editing.rs"]
mod editing;
#[path = "menu/host_state.rs"]
mod host_state;
#[cfg(test)]
#[path = "menu/host_state_tests.rs"]
mod host_state_tests;
#[path = "menu/interaction.rs"]
mod interaction;
#[path = "menu/shortcuts.rs"]
mod shortcuts;
#[path = "menu/source.rs"]
mod source;
#[path = "menu/tool_scope.rs"]
mod tool_scope;
pub(in crate::editor::workbench) use source::{MenuEditSource, MenuEditState};

impl EditorWorkbench {
    /// 菜单真实命中矩形；调用者不用另算行高、DPI 或级联位置。
    pub fn menu_command_rect(&self, command: &str) -> Option<Rect> {
        self.menu.command_rect(command)
    }
    /// 目录菜单与文件菜单共用宿主新建目录，并投影同一份真实可用性。
    /// 当前项目新建目录的只读投影，供宿主/Explorer/扩展审查共享同一资格与图标。
    pub fn project_creation_items(&self) -> Vec<MenuItem> {
        let mut items = self.profile.project_creation_menu_factory.map_or_else(
            || {
                vec![
                    MenuItem::new("project/new_file", t("editor.project.new_file"))
                        .icon(SemanticIcon::NewFile),
                    MenuItem::new("project/new_folder", t("editor.project.new_folder"))
                        .icon(SemanticIcon::FolderPlus),
                    MenuItem::new("project/new_markdown", "Markdown (.md)")
                        .icon(SemanticIcon::Manual),
                ]
            },
            |factory| factory(),
        );
        self.read_state(|s| {
            host_state::apply(
                &mut items,
                &s.menu_item_states().cloned().collect::<Vec<_>>(),
                "",
            )
        });
        items
    }

    pub(in crate::editor::workbench) fn editor_menu_items(&self) -> Vec<MenuItem> {
        self.read_state(|state| Self::menu_items_for_state(state, &self.profile))
    }

    fn menu_bar_items_for_state(
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> Vec<MenuItem> {
        Self::menu_items_for_state(state, profile)
            .into_iter()
            .filter(|menu| {
                profile.menu_bar_keys.is_empty()
                    || profile.menu_bar_keys.contains(&menu.key.as_str())
            })
            .collect()
    }

    fn menu_items_for_profile(profile: &EditorWorkbenchProfile) -> Vec<MenuItem> {
        profile
            .menu_factory
            .map_or_else(Vec::new, |factory| factory())
    }

    pub(in crate::editor::workbench) fn menu_items_for_state(
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> Vec<MenuItem> {
        let mut items = Self::menu_items_for_profile(profile);
        if let Some(domain) = state.document_ui {
            if let Some(edit) = items.iter_mut().find(|item| item.key == "edit") {
                let additions = Self::menu_items_for_profile(&domain)
                    .into_iter()
                    .find(|item| item.key == "edit")
                    .map(|item| item.children)
                    .unwrap_or_default();
                for item in additions.into_iter().filter(|item| !item.separator) {
                    let command = if item.key.contains('/') {
                        item.key.clone()
                    } else {
                        format!("edit/{}", item.key)
                    };
                    if !edit.children.iter().any(|existing| {
                        existing.key == item.key || format!("edit/{}", existing.key) == command
                    }) {
                        edit.children.push(item);
                    }
                }
            }
            items.extend(
                Self::menu_items_for_profile(&domain)
                    .into_iter()
                    .filter(|item| {
                        !matches!(
                            item.key.as_str(),
                            "file" | "edit" | "view" | "help" | "window"
                        )
                    }),
            );
        }
        Self::append_workspace_menu(&mut items, profile.layout.show_ai_panel);
        if let Some(window) = items.iter_mut().find(|item| item.key == "window") {
            let mut panels = state.registered_host_panels.values().collect::<Vec<_>>();
            panels.sort_by(|a, b| a.descriptor.id.cmp(&b.descriptor.id));
            for panel in panels {
                let key = format!("window/show/{}", panel.descriptor.id);
                if !window.children.iter().any(|item| item.key == key) {
                    window.children.push(
                        MenuItem::new(key, &panel.descriptor.label).icon(
                            panel
                                .icon
                                .as_deref()
                                .and_then(crate::SemanticIcon::from_key)
                                .or_else(|| Self::dock_panel_icon(&panel.descriptor.id))
                                .unwrap_or(crate::SemanticIcon::Fallback),
                        ),
                    );
                }
            }
        }
        if profile.layout.show_tool_shelf
            && let Some(window) = items.iter_mut().find(|item| item.key == "window")
        {
            window.children.insert(
                0,
                MenuItem::new("tools", t("workspace.tools")).icon(crate::SemanticIcon::Tools),
            );
        }
        if let Some(file) = items.iter_mut().find(|item| item.key == "file") {
            file.children.extend(
                state
                    .scene_documents
                    .recent_paths
                    .iter()
                    .take(5)
                    .enumerate()
                    .map(|(index, path)| {
                        let label = std::path::Path::new(path).file_name().map_or_else(
                            || path.clone(),
                            |name| name.to_string_lossy().into_owned(),
                        );
                        MenuItem::new(
                            format!("open_recent_{index}"),
                            t("workbench.menu.recent").replace("{name}", &label),
                        )
                    }),
            );
        }
        shortcuts::apply_current(
            &mut items,
            profile.interaction.shortcuts,
            state.scene_edit_modes.active().as_str(),
        );
        host_state::apply(
            &mut items,
            &state.menu_item_states().cloned().collect::<Vec<_>>(),
            "",
        );
        items
    }

    /// 将动态最近项目菜单键解析为宿主可执行的标准打开命令。
    pub(in crate::editor::workbench) fn recent_project_command(
        &self,
        clicked_key: &str,
    ) -> Option<EditorWorkbenchCommand> {
        let index = clicked_key
            .strip_prefix("file/open_recent_")
            .or_else(|| clicked_key.strip_prefix("open_recent_"))?
            .parse::<usize>()
            .ok()?;
        self.read_state(|state| {
            state.scene_documents.recent_paths.get(index).map(|path| {
                EditorWorkbenchCommand::new("document/open_file")
                    .with_payload(serde_json::json!({ "path": path }).to_string())
            })
        })
    }

    pub(in crate::editor::workbench) fn editor_menu_for_state(
        rect: Rect,
        state: &EditorWorkbenchState,
        profile: &EditorWorkbenchProfile,
    ) -> Menu {
        let brand_width = profile.brand_width.max(0.0);
        let mut menu = Menu::new(
            MenuConfig {
                mode: MenuMode::Horizontal,
                theme: MenuTheme::Auto,
                selectable: false,
                item_height: rect.height,
                dropdown_width: 280.0,
            },
            Self::menu_bar_items_for_state(state, profile),
        )
        .position(rect.x + brand_width, rect.y)
        .size((rect.width - brand_width).max(1.0), rect.height);
        menu.set_open_key(state.open_menu.clone());
        menu.update_transform(&Transform2D::identity());
        menu
    }

    pub(in crate::editor::workbench) fn synchronize_menu_model(&mut self) {
        let rect = self.menu_bar_rect();
        let profile = self.profile;
        let menu_update = self.read_state(|state| {
            (state.scene_documents.recent_paths != self.menu_recent_paths
                || state.host_panel_catalog_revision != self.menu_panel_revision)
                .then(|| {
                    (
                        Self::menu_bar_items_for_state(state, &profile),
                        state.scene_documents.recent_paths.clone(),
                    )
                })
        });
        if let Some((items, recent_paths)) = menu_update {
            self.menu.items = items;
            self.menu_recent_paths = recent_paths;
            self.menu_host_revision = self.read_state(|state| state.host_menu_revision);
            self.menu_panel_revision = self.read_state(|state| state.host_panel_catalog_revision);
        }
        if self.menu_host_revision != self.read_state(|state| state.host_menu_revision) {
            let states =
                self.read_state(|state| state.menu_item_states().cloned().collect::<Vec<_>>());
            host_state::apply(&mut self.menu.items, &states, "");
            self.menu_host_revision = self.read_state(|state| state.host_menu_revision);
        }
        if self.visible_menu_open() {
            self.project_text_edit_menu_state();
        }
        let brand_width = self.profile.brand_width.max(0.0);
        self.menu
            .transform
            .set_position(rect.x + brand_width, rect.y);
        self.menu.size = ((rect.width - brand_width).max(1.0), rect.height.max(1.0));
        self.menu.config.item_height = rect.height.max(1.0);
        self.menu.transform.mark_dirty();
        self.menu.update_transform(&self.transform.world_transform);
        self.layout_window_chrome();
    }

    pub(in crate::editor::workbench) fn draw_menu_overlay(&mut self, ctx: &mut UIRenderContext) {
        self.synchronize_menu_model();
        Component::render(&mut self.menu, ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_menu_key_resolves_to_standard_open_project_command() {
        let workbench = EditorWorkbench::new(1000.0, 700.0);
        workbench.set_scene_documents(EditorSceneDocumentModel {
            recent_paths: vec!["parts/mounting-plate.xm".to_string()],
            ..EditorSceneDocumentModel::default()
        });

        let command = workbench
            .recent_project_command("file/open_recent_0")
            .expect("最近项目应解析为打开命令");
        assert_eq!(command.key, "document/open_file");
        let payload = command.payload.expect("打开命令必须携带最近项目路径");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&payload).expect("payload 应是有效 JSON"),
            serde_json::json!({ "path": "parts/mounting-plate.xm" })
        );
        assert!(
            workbench
                .recent_project_command("file/open_recent_1")
                .is_none()
        );
    }
}
