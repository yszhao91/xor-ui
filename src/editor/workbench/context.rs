//! 工作台各区域的统一右键菜单。

use serde_json::json;
use xor_ui::core::{EventCtx, EventPropagation, PointerButton, PointerPhase, SemanticIcon};
use xor_ui::general::ContextMenuItem;

use super::*;

#[path = "context/hierarchy.rs"]
mod hierarchy;
mod host_items;
mod items;
mod secondary;
mod target;
mod tool_groups;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum WorkbenchContextTarget {
    Hierarchy(String),
    Scene(Option<String>),
    Project(Option<String>),
    Inspector(String),
    Panel(String),
    /// 本宿主当前可见宽Ribbon的稳定组；不复用Dock面板身份。
    RibbonGroup(String),
    Terminal(u64),
}

#[derive(Debug, Clone, Copy)]
pub(super) struct ContextPointerGesture {
    start: Point,
    moved: bool,
    opened: bool,
    tool_owned: bool,
}

impl ContextPointerGesture {
    pub(super) fn mark_navigation_used(&mut self) {
        self.moved = true;
    }
}

impl WorkbenchContextTarget {
    pub(super) fn payload(&self) -> String {
        match self {
            Self::Hierarchy(entity_id) => {
                json!({ "scope": "hierarchy", "entity_id": entity_id }).to_string()
            }
            Self::Scene(entity_id) => {
                json!({ "scope": "scene", "entity_id": entity_id }).to_string()
            }
            Self::Project(asset_id) => {
                json!({ "scope": "project", "asset_id": asset_id }).to_string()
            }
            Self::Inspector(entity_id) => {
                json!({ "scope": "inspector", "entity_id": entity_id }).to_string()
            }
            Self::Panel(panel_id) => json!({ "scope": "panel", "panel_id": panel_id }).to_string(),
            Self::RibbonGroup(id) => {
                json!({ "scope": "toolbar_group", "group_id": id }).to_string()
            }
            Self::Terminal(id) => json!({ "scope": "terminal", "session_id": id }).to_string(),
        }
    }
}

impl EditorWorkbench {
    pub(super) fn dispatch_context_menu_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.dispatch_tool_secondary(ctx, event, false) {
            return EventPropagation::Stop;
        }
        if event.is_pointer_button_event(PointerPhase::Down, PointerButton::Right) {
            self.context_pointer =
                self.transform
                    .event_point_to_local(event)
                    .map(|start| ContextPointerGesture {
                        start,
                        moved: false,
                        opened: false,
                        tool_owned: false,
                    });
            // 新一轮右键只记录手势，不能在按下时抢走视口旋转。
            self.context_menu.set_open(false);
            self.with_state(|state| state.context_menu_request = None);
            ctx.request_redraw();
            return EventPropagation::Continue;
        }
        if event.is_pointer_event(PointerPhase::Move)
            && let Some(point) = self.transform.event_point_to_local(event)
            && let Some(gesture) = self.context_pointer.as_mut()
        {
            let dx = point.x - gesture.start.x;
            let dy = point.y - gesture.start.y;
            gesture.moved |= dx * dx + dy * dy > 25.0;
        }

        // 原生捕获路径可能只有 Down/Up，没有合成 Click。静止松开即打开；
        // 拖动手势保留到可能随后到来的 Click，避免观察旋转结束后误弹菜单。
        let is_right_trigger = (event
            .is_pointer_button_event(PointerPhase::Up, PointerButton::Right)
            && self
                .context_pointer
                .as_ref()
                .is_some_and(|gesture| !gesture.moved && !gesture.opened))
            || (event.is_pointer_button_event(PointerPhase::Click, PointerButton::Right)
                && !self
                    .context_pointer
                    .take()
                    .is_some_and(|gesture| gesture.moved || gesture.opened));
        if is_right_trigger
            && let Some(point) = self.transform.event_point_to_local(event)
            && let Some(target) = self.context_target_at(point)
        {
            self.context_target = Some(target.clone());
            if let Some(gesture) = self.context_pointer.as_mut() {
                gesture.opened = true;
            }
            let area = match &target {
                WorkbenchContextTarget::Hierarchy(_) => EditorContextArea::Hierarchy,
                WorkbenchContextTarget::Scene(_) => EditorContextArea::Scene,
                WorkbenchContextTarget::Project(_) => EditorContextArea::Project,
                WorkbenchContextTarget::Inspector(_) => EditorContextArea::Inspector,
                WorkbenchContextTarget::Panel(_)
                | WorkbenchContextTarget::Terminal(_)
                | WorkbenchContextTarget::RibbonGroup(_) => EditorContextArea::Panel,
            };
            if self.open_terminal_text_menu(ctx, point, &target) {
                return EventPropagation::Stop;
            }
            if self.open_output_log_menu(point, &target) {
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
            if self.open_tool_group_menu(point, event.pointer_position(), &target) {
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
            // 专属组目标失效时到此取消，不能退化为领域/面板菜单。
            if matches!(target, WorkbenchContextTarget::RibbonGroup(_)) {
                return EventPropagation::Stop;
            }
            if matches!(target, WorkbenchContextTarget::Project(_))
                && self.read_state(|s| s.project_browser.enabled)
            {
                self.open_host_context_menu(point, project_browser::context_menu::items(self));
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
            if self.read_state(|state| state.host_managed_context_menu) {
                let has_target = match &target {
                    WorkbenchContextTarget::Hierarchy(id)
                    | WorkbenchContextTarget::Inspector(id) => !id.is_empty(),
                    WorkbenchContextTarget::Scene(id) | WorkbenchContextTarget::Project(id) => {
                        id.is_some()
                    }
                    WorkbenchContextTarget::Panel(_)
                    | WorkbenchContextTarget::Terminal(_)
                    | WorkbenchContextTarget::RibbonGroup(_) => false,
                };
                self.with_state(|state| {
                    state.context_menu_request = Some((area, point, has_target))
                });
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
            let items = self
                .read_state(|state| state.context_menu_items.get(&area).cloned())
                .unwrap_or_else(|| {
                    self.profile
                        .interaction
                        .context_menu_factory
                        .map_or_else(|| self.context_items(&target), |factory| factory(area))
                });
            self.context_menu.items = items;
            self.context_menu.size = self.size;
            self.context_menu.config = xor_ui::ContextMenuConfig {
                trigger_on_right_click: false,
                ..Default::default()
            };
            self.context_menu
                .update_transform(&self.transform.world_transform);
            self.context_menu.open_at(point);
            ctx.request_redraw();
            return EventPropagation::Stop;
        }

        if !self.context_menu.is_open() && !is_right_trigger {
            return EventPropagation::Continue;
        }
        if event.is_pointer_button_event(PointerPhase::Click, PointerButton::Right) {
            return EventPropagation::Stop;
        }
        let propagation = Component::handle_event(&mut self.context_menu, ctx, event);
        if let Some(key) = self.context_menu.take_clicked_key() {
            let create_command = self.profile.interaction.create_object_command;
            if let Some(target) = self.context_target.take() {
                if self.handle_tool_group_menu(ctx, &key, &target) {
                    return EventPropagation::Stop;
                }
                if self.handle_terminal_text_menu(ctx, &key, &target) {
                    return EventPropagation::Stop;
                }
                if self.handle_output_log_menu(ctx, &key, &target) {
                    return EventPropagation::Stop;
                }
                if self.handle_chat_menu(ctx, &key, &target) {
                    return EventPropagation::Stop;
                }
                // 原Writer回执可更新选区；旧文件菜单不能据此改投新条目。
                if key.starts_with("project/")
                    && let WorkbenchContextTarget::Project(selected) = &target
                    && self.read_state(|s| {
                        s.project_browser.enabled
                            && s.project_browser.selected.as_ref() != selected.as_ref()
                    })
                {
                    return EventPropagation::Stop;
                }
                if key.starts_with("project/") && self.apply_project_file_ui(ctx, &key) {
                    ctx.request_redraw();
                    return EventPropagation::Stop;
                } else if key == "scene/tool_select" {
                    if self.read_state(|state| state.scene_tool.is_sketch_tool()) {
                        self.dispatch_tool_cancel(ctx);
                    }
                    self.dispatch_action(EditorAction::SetSceneTool(SceneToolMode::Select));
                } else if key == "scene/tool_move" {
                    if self.read_state(|state| state.scene_tool.is_sketch_tool()) {
                        self.dispatch_tool_cancel(ctx);
                    }
                    self.dispatch_action(EditorAction::SetSceneTool(SceneToolMode::Move));
                } else if key == "inspector/add_component" {
                    self.open_component_picker(ctx);
                } else if key == "edit/rename" {
                    if let WorkbenchContextTarget::Hierarchy(entity_id) = target {
                        self.open_rename_prompt(ctx, entity_id);
                    }
                } else if key == "hierarchy/create_folder" {
                    if let WorkbenchContextTarget::Hierarchy(parent_id) = target {
                        self.open_folder_prompt(ctx, parent_id);
                    }
                } else if key.starts_with("hierarchy/toggle_")
                    || key.starts_with("hierarchy/set_layer/")
                {
                    if let WorkbenchContextTarget::Hierarchy(entity_id) = &target {
                        self.queue_hierarchy_state_command(&key, entity_id);
                    }
                } else if !create_command.is_empty()
                    && (key == create_command || key == format!("{create_command}_child"))
                {
                    self.open_object_picker(ctx);
                } else if key.starts_with("ai/") {
                    self.dock_layout.activate_tab_by_key("ai_assistant");
                    self.queue_context_ai_request(&key, &target);
                } else if key == "window/float_panel" {
                    if let WorkbenchContextTarget::Panel(panel_id) = target {
                        let position = event.pointer_position().unwrap_or_default();
                        self.dock_layout.detach_tab_by_key(&panel_id, position);
                    }
                } else if key == "window/close_panel" {
                    if let WorkbenchContextTarget::Panel(panel_id) = target {
                        if let Some(path) = panel_id.strip_prefix("text:") {
                            self.request_text_close(path);
                        } else {
                            self.dock_layout.close_tab_by_key(&panel_id);
                        }
                    }
                } else if key == "window/reset_layout" {
                    self.request_reset_dock_layout();
                } else if self.read_state(|state| state.host_managed_context_menu) {
                    // 复用顶部菜单的唯一执行路径，工具切换、文件对话框和面板均走同一协议。
                    self.apply_menu_result(ctx, Some(key), None);
                } else {
                    self.dispatch_action(EditorAction::QueueHostCommand(
                        EditorWorkbenchCommand::new(key).with_payload(target.payload()),
                    ));
                }
            }
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if self.context_menu.is_open() {
            // 弹出菜单期间滚轮、按键和鼠标不能穿透到模型。
            EventPropagation::Stop
        } else {
            propagation
        }
    }

    pub(super) fn draw_context_menu(&mut self, ctx: &mut UIRenderContext) {
        Component::render(&mut self.context_menu, ctx);
    }
}
