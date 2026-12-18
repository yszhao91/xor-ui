//! 选择与Inspector会话协调。
use super::*;
use crate::SceneEditCapability;
impl EditorWorkbenchState {
    pub(in crate::editor::workbench) fn focus_console(&mut self) {
        self.console_input.focused = true;
    }

    pub(in crate::editor::workbench) fn select_entity(&mut self, entity_id: &str) {
        self.select_entities([entity_id.to_string()], entity_id);
    }

    pub(in crate::editor::workbench) fn select_entities(
        &mut self,
        entity_ids: impl IntoIterator<Item = String>,
        primary_id: &str,
    ) {
        // Inspector 注册表同时覆盖层级实体和宿主发布的瞬态子对象，是唯一选择注册表。
        let known = self
            .entity_inspectors
            .keys()
            .map(String::as_str)
            .collect::<HashSet<_>>();
        let mut seen = HashSet::new();
        let mut selected = entity_ids
            .into_iter()
            .filter(|entity_id| known.contains(entity_id.as_str()))
            .filter(|entity_id| seen.insert(entity_id.clone()))
            .collect::<Vec<_>>();
        if selected.is_empty() {
            let selection_changed = !self.selected_entity_ids.is_empty();
            let primary_known = known.contains(self.selected_entity_id.as_str());
            if selection_changed {
                self.retire_selection_inspector_input();
            }
            self.selected_entity_ids.clear();
            if self.entities.is_empty() {
                self.selected_entity_id.clear();
            }
            if !primary_known && let Some(entity) = self.entities.first() {
                self.selected_entity_id = entity.id.clone();
            }
            return;
        }
        let primary = if selected.iter().any(|entity_id| entity_id == primary_id) {
            primary_id.to_string()
        } else {
            selected.last().cloned().unwrap_or_default()
        };
        selected.retain(|entity_id| entity_id != &primary);
        selected.push(primary.clone());
        // 真实主选项位于末尾：比较最终有序选区，不能把调用方输入顺序当身份。
        let selection_changed = self.selected_entity_ids != selected;
        let documents = selected
            .iter()
            .filter_map(|entity_id| {
                self.entity_inspectors.values().find_map(|inspector| {
                    inspector
                        .session()
                        .selection_documents()
                        .iter()
                        .find(|document| document.selected_entity_ids.first() == Some(entity_id))
                        .cloned()
                })
            })
            .collect::<Vec<_>>();
        if selection_changed {
            self.retire_selection_inspector_input();
        }
        if let Some(inspector) = self.entity_inspectors.get_mut(&primary) {
            inspector.synchronize_documents(documents);
        }
        self.selected_entity_ids = selected;
        self.selected_entity_id = primary;
    }

    /// 真实选区换代退休原Grid草稿和动作；未带作用域的宿主定位意图不等于旧草稿。
    fn retire_selection_inspector_input(&mut self) {
        self.selected_inspector_mut().discard_pending_author_input();
        self.inspector_update_pending = false;
        self.inspector_operation = None;
        self.clear_tool_inspector();
    }

    pub(in crate::editor::workbench) fn selected_inspector(&self) -> &EditorInspector {
        if let Some(tool) = &self.tool_inspector {
            return tool;
        }
        if self.selected_entity_ids.is_empty() {
            return &self.empty_inspector;
        }
        self.entity_inspectors
            .get(&self.selected_entity_id)
            .unwrap_or(&self.empty_inspector)
    }

    pub(in crate::editor::workbench) fn selected_inspector_mut(&mut self) -> &mut EditorInspector {
        if let Some(tool) = &mut self.tool_inspector {
            tool.set_asset_previews(self.asset_previews.clone());
            return tool;
        }
        if self.selected_entity_ids.is_empty() {
            return &mut self.empty_inspector;
        }
        let inspector = self
            .entity_inspectors
            .get_mut(&self.selected_entity_id)
            .unwrap_or(&mut self.empty_inspector);
        inspector.set_asset_previews(self.asset_previews.clone());
        inspector
    }

    pub(in crate::editor::workbench) fn selected_property(
        &self,
        key: &str,
    ) -> Option<&InspectorValue> {
        self.selected_inspector().value(key)
    }

    pub(in crate::editor::workbench) fn mark_inspector_update(
        &mut self,
        operation: impl Into<String>,
    ) {
        self.inspector_update_pending = true;
        self.inspector_operation = Some(operation.into());
    }

    pub(in crate::editor::workbench) fn set_expanded_entities(
        &mut self,
        expanded_entity_ids: Vec<String>,
    ) {
        self.expanded_entity_ids = expanded_entity_ids;
    }

    pub(in crate::editor::workbench) fn set_hierarchy_scroll_row(&mut self, row: usize) {
        self.hierarchy_scroll_row = row;
    }

    pub(in crate::editor::workbench) fn set_scene_tool(&mut self, tool: SceneToolMode) {
        if self.camera_drag.take().is_some() {
            self.host_commands
                .push(super::super::EditorWorkbenchCommand::new("camera/drag/off"));
        }
        self.scene_tool = tool;
        if self
            .scene_edit_mode_registry
            .get(self.scene_edit_modes.active())
            .is_some_and(|mode| mode.has_capability(SceneEditCapability::PRESERVE_TOOL_CONTEXT))
        {
            return;
        }
        if self.profile.interaction.auto_activate_sketch_mode && tool.is_sketch_tool() {
            self.scene_edit_modes.activate(SceneEditModeId::SKETCH);
        }
        if matches!(
            tool,
            SceneToolMode::Rect
                | SceneToolMode::CenterRect
                | SceneToolMode::Line
                | SceneToolMode::Ray
                | SceneToolMode::InfiniteLine
                | SceneToolMode::RegionSelect
                | SceneToolMode::Trim
                | SceneToolMode::Split
                | SceneToolMode::Extend
                | SceneToolMode::Offset
                | SceneToolMode::Polyline
                | SceneToolMode::Point
                | SceneToolMode::Circle
                | SceneToolMode::Circle3Point
                | SceneToolMode::Arc
                | SceneToolMode::CenterArc
                | SceneToolMode::Parabola
                | SceneToolMode::Hyperbola
                | SceneToolMode::RationalConic
                | SceneToolMode::Ellipse
                | SceneToolMode::Slot
                | SceneToolMode::Polygon
                | SceneToolMode::Bezier
                | SceneToolMode::BSpline
                | SceneToolMode::EllipticArc
                | SceneToolMode::ArcSlot
                | SceneToolMode::ConstructionLine
        ) {
            self.scene_view_mode = SceneViewMode::TwoD;
        }
    }

    pub(in crate::editor::workbench) fn set_scene_edit_mode(
        &mut self,
        mode: SceneEditModeId,
    ) -> bool {
        let Some(descriptor) = self.scene_edit_mode_registry.get(&mode) else {
            return false;
        };
        let default_tool = descriptor.default_scene_tool();
        let view_mode = descriptor.default_view_mode();
        if self.scene_edit_modes.activate(mode) {
            self.scene_tool = default_tool;
            self.scene_view_mode = view_mode;
            return true;
        }
        false
    }

    pub(in crate::editor::workbench) fn pop_scene_edit_mode(&mut self) -> bool {
        if self.scene_edit_modes.pop() {
            let active = self.scene_edit_modes.active().clone();
            if let Some(descriptor) = self.scene_edit_mode_registry.get(&active) {
                self.scene_tool = descriptor.default_scene_tool();
                self.scene_view_mode = descriptor.default_view_mode();
            }
            return true;
        }
        false
    }

    pub(in crate::editor::workbench) fn set_scene_view_mode(&mut self, mode: SceneViewMode) {
        self.scene_view_mode = mode;
    }

    pub(in crate::editor::workbench) fn toggle_play_mode(&mut self) {
        self.play_mode = !self.play_mode;
        if !self.play_mode {
            self.runtime_paused = false;
            self.runtime_initializing = false;
        }
    }

    pub(in crate::editor::workbench) fn set_open_menu(&mut self, open_menu: Option<String>) {
        self.open_menu = open_menu;
    }

    pub(in crate::editor::workbench) fn set_hovered_toolbar_key(
        &mut self,
        hovered_toolbar_key: Option<String>,
    ) {
        self.hovered_toolbar_key = hovered_toolbar_key;
    }

    pub(in crate::editor::workbench) fn record_console_command(&mut self, command: String) {
        self.console.record_context_command(command);
    }

    pub(in crate::editor::workbench) fn submit_console_input(&mut self) -> Option<String> {
        self.console.submit(&mut self.console_input)
    }
}

#[cfg(test)]
#[path = "selection/tool_context_tests.rs"]
mod tool_context_tests;
