//! 右键命中只选择对应文件或对象身份，菜单动作仍由原事件入口解释。
use super::*;
impl EditorWorkbench {
    pub(super) fn context_target_at(&self, point: Point) -> Option<WorkbenchContextTarget> {
        if let Some(id) = self.ribbon_group_at(point) {
            return Some(WorkbenchContextTarget::RibbonGroup(id));
        }
        for (panel_id, panel_rect) in self.dock_layout.get_active_panel_rects() {
            if !panel_rect.contains(point) {
                continue;
            }
            if point.y <= panel_rect.y + DOCK_TAB_BAR_HEIGHT {
                return Some(WorkbenchContextTarget::Panel(panel_id));
            }
            let content = Self::dock_content_rect(panel_rect);
            return match panel_id.as_str() {
                "explorer" | "project" if self.read_state(|s| s.project_browser.enabled) => {
                    let path = self.read_state(|s| {
                        if panel_id == "explorer" {
                            s.project_browser.explorer.key_at_point(point)
                        } else if s.project_browser.catalog {
                            Self::project_asset_tiles(content, s)
                                .into_iter()
                                .find(|(_, r)| r.contains(point))
                                .and_then(|(asset, _)| {
                                    project_browser::catalog::relative_path(s, &asset)
                                })
                        } else {
                            project_browser::grid::tiles(
                                project_browser::rendering::body_rect(content, true),
                                &s.project_browser,
                            )
                            .into_iter()
                            .find(|(_, r)| r.contains(point))
                            .map(|(e, _)| e.path)
                        }
                    });
                    self.with_state(|s| {
                        s.project_browser.selected = path.clone();
                        s.project_browser.focus = Some(panel_id.clone());
                    });
                    Some(WorkbenchContextTarget::Project(path))
                }
                "hierarchy" => {
                    let target = self
                        .read_state(|state| Self::hierarchy_tree_for_state(content, state))
                        .key_at_point(point)
                        .unwrap_or_default();
                    let target_selected =
                        self.read_state(|state| state.selected_entity_ids.contains(&target));
                    if !target.is_empty() && !target_selected {
                        self.dispatch_action(EditorAction::SelectEntities {
                            entity_ids: vec![target.clone()],
                            primary_id: target.clone(),
                        });
                    }
                    Some(WorkbenchContextTarget::Hierarchy(target))
                }
                "scene" => Some(WorkbenchContextTarget::Scene(self.read_state(|state| {
                    (!state.selected_entity_ids.is_empty())
                        .then(|| state.selected_entity_id.clone())
                }))),
                "project" => {
                    let asset_id = self.read_state(|state| {
                        Self::project_asset_tiles(content, state)
                            .into_iter()
                            .find(|(_, tile)| tile.contains(point))
                            .map(|(asset, _)| asset.id)
                    });
                    if let Some(asset_id) = &asset_id {
                        self.dispatch_action(EditorAction::SelectAsset(asset_id.clone()));
                    }
                    Some(WorkbenchContextTarget::Project(asset_id))
                }
                "inspector" if self.read_state(|s| s.tool_inspector.is_some()) => {
                    Some(WorkbenchContextTarget::Panel(panel_id))
                }
                "inspector" => Some(WorkbenchContextTarget::Inspector(self.selected_entity_id())),
                "terminal" if self.profile.terminal_enabled => self.read_state(|s| {
                    Some(
                        if terminal::presentation::screen(content, s.terminal.entries.len())
                            .contains(point)
                        {
                            WorkbenchContextTarget::Terminal(
                                s.terminal.entries[s.terminal.active].0,
                            )
                        } else {
                            WorkbenchContextTarget::Panel(panel_id)
                        },
                    )
                }),
                _ => Some(WorkbenchContextTarget::Panel(panel_id)),
            };
        }
        None
    }
}
