//! 菜单事件、临时层关闭与标准宿主命令分发。
use super::super::super::*;

impl EditorWorkbench {
    pub(in crate::editor::workbench) fn visible_menu_open(&self) -> bool {
        self.mode == WorkbenchMode::Main
            && (self.menu.current_open_key().is_some()
                || self.read_state(|state| state.open_menu.is_some()))
    }
    pub(in crate::editor::workbench) fn dispatch_menu_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        // 浮动工作台没有菜单表面；隐藏的主壳几何不能形成不可见输入层。
        if self.mode != WorkbenchMode::Main {
            return EventPropagation::Continue;
        }
        let state_open = self.read_state(|state| state.open_menu.clone());
        let open = self.menu.current_open_key().is_some() || state_open.is_some();
        let in_menu_bar = self
            .transform
            .event_point_to_local(event)
            .is_some_and(|point| self.menu_bar_rect().contains(point));
        if !open && !in_menu_bar && !event.is_key_down(KeyCode::F10) {
            return EventPropagation::Continue;
        }
        self.prepare_top_menu_text_state(ctx, open);
        self.synchronize_menu_model();
        if event.is_primary_pointer_event(crate::PointerPhase::Down)
            && let Some(id) = ctx.focused()
        {
            // 菜单拥有按压手势，但原 Runtime 文字焦点仍是命令目标。
            ctx.request_focus(id);
        }

        let in_menu_area = self
            .menu
            .transform
            .event_point_to_local(event)
            .is_some_and(|point| self.menu.is_inside_interaction_area(point));

        let propagation = Component::handle_event(&mut self.menu, ctx, event);
        self.capture_top_menu_text_source(ctx, open);
        let outside_menu_area = open && !in_menu_area;
        let outside_primary_pointer = event
            .is_primary_pointer_event(xor_ui::core::PointerPhase::Down)
            || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Up)
            || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Click)
            || event.is_primary_pointer_event(xor_ui::core::PointerPhase::DoubleClick);

        if propagation == EventPropagation::Continue
            && outside_menu_area
            && (outside_primary_pointer
                || matches!(event, UiEvent::Window(xor_ui::core::WindowEvent::Unfocused)))
        {
            self.menu.set_open_key(None::<String>);
        }
        let clicked_key = self.menu.take_clicked_key();
        let open_key = self.menu.current_open_key().map(str::to_string);
        let state_changed = state_open != open_key;
        if open_key.is_some() {
            // F10在本事件内接管输入；立即清理背景提示，不依赖下一次同步或鼠标事件。
            self.clear_hover_state(ctx);
        }
        if clicked_key.is_some() || state_changed {
            self.apply_top_menu_result(ctx, clicked_key, open_key);
        }
        if propagation == EventPropagation::Stop || state_changed {
            ctx.request_redraw();
        }
        if outside_menu_area
            && (event.is_pointer_event(xor_ui::core::PointerPhase::Move) || outside_primary_pointer)
        {
            return EventPropagation::Stop;
        }
        propagation
    }

    pub(in crate::editor::workbench) fn apply_menu_result(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        clicked_key: Option<String>,
        open_key: Option<String>,
    ) {
        // 先关闭原菜单状态，再沿正常事件管线执行文字动作，保留各面板提交消费者。
        self.dispatch_action(EditorAction::SetOpenMenu(open_key));
        if self.visible_menu_open() {
            self.project_text_edit_menu_state();
        } else {
            self.menu_edit_state = None;
        }
        let mut actions = Vec::new();
        if let Some(clicked_key) = clicked_key {
            if self.apply_focused_text_edit(ctx, &clicked_key) {
                return;
            }
            if self.apply_region_command(ctx, &clicked_key)
                || self.apply_terminal_command(ctx, &clicked_key)
                || self.apply_project_file_ui(ctx, &clicked_key)
                || self.apply_chat_position_command(ctx, &clicked_key)
            {
                self.dispatch_actions(actions);
                return;
            }
            let clicked_key = if clicked_key == "scene/repeat_last_tool" {
                let Some(command) = self.repeatable_tool_command() else {
                    return;
                };
                command
            } else {
                clicked_key
            };
            if let Some(tool) = self
                .profile
                .interaction
                .menu_tool_resolver
                .and_then(|resolve| resolve(clicked_key.as_str()))
            {
                let previous = self.read_state(|state| state.scene_tool);
                if previous != tool && previous.is_sketch_tool() {
                    self.dispatch_tool_cancel(ctx);
                }
                actions.push(EditorAction::SetSceneTool(tool));
                actions.push(EditorAction::RecordConsoleCommand(format!(
                    "tool:{}",
                    tool.i18n_key()
                )));
                self.dispatch_actions(actions);
                if tool.is_sketch_tool() {
                    self.with_state(|state| {
                        state.last_tool_command =
                            Some((state.scene_edit_modes.active().clone(), clicked_key))
                    });
                }
                ctx.clear_focus();
                ctx.request_redraw();
                return;
            }
            if self.profile.interaction.finish_edit_mode_command == Some(clicked_key.as_str()) {
                actions.push(EditorAction::PopSceneEditMode);
            }
            // 先处理原工作台命令，避免把恢复布局等命令误当成待新建的面板ID。
            if self.apply_ui_command(&EditorWorkbenchCommand::new(clicked_key.clone())) {
                self.dispatch_actions(actions);
                ctx.request_redraw();
                return;
            }
            if let Some(panel_id) = clicked_key.strip_prefix("window/toggle/") {
                if panel_id == "console" && self.profile.terminal_enabled {
                    self.apply_terminal_command(ctx, "terminal/toggle");
                    self.dispatch_actions(actions);
                    return;
                }
                let opening = !self.dock_layout.contains_tab_key(panel_id);
                self.toggle_panel(panel_id);
                if opening && panel_id == "console" {
                    let input_id = self.read_state(|state| state.console_input.id());
                    self.with_state(EditorWorkbenchState::focus_console);
                    ctx.request_focus(input_id);
                    ctx.request_redraw();
                }
                self.dispatch_actions(actions);
                return;
            }
            if let Some(panel_id) = clicked_key.strip_prefix("window/") {
                if panel_id == "console" && self.profile.terminal_enabled {
                    self.open_terminal(ctx);
                    self.dispatch_actions(actions);
                    return;
                }
                self.show_panel(panel_id);
                if panel_id == "console" {
                    // “窗口 > 控制台”不仅恢复 Tab，还把输入焦点交给持久 Input，
                    // 使开发者可以立即键入命令而无需再点击一次。
                    let input_id = self.read_state(|state| state.console_input.id());
                    self.with_state(EditorWorkbenchState::focus_console);
                    ctx.request_focus(input_id);
                    ctx.request_redraw();
                }
                self.dispatch_actions(actions);
                return;
            }
            if clicked_key == "ai/assistant" {
                self.show_panel("ai_assistant");
                self.dispatch_actions(actions);
                return;
            }
            if clicked_key == "edit/project_settings" {
                ctx.submit_action(
                    xor_ui::EditorSettingsWindowRequest::new(EditorSettingKind::Project)
                        .into_application_action(),
                );
                self.dispatch_actions(actions);
                return;
            }
            if clicked_key == "edit/editor_settings" {
                ctx.submit_action(
                    xor_ui::EditorSettingsWindowRequest::new(EditorSettingKind::Editor)
                        .into_application_action(),
                );
                self.dispatch_actions(actions);
                return;
            }
            let create_command = self.profile.interaction.create_object_command;
            if !create_command.is_empty()
                && (clicked_key == create_command
                    || clicked_key == format!("{create_command}_child"))
            {
                self.open_object_picker(ctx);
                self.dispatch_actions(actions);
                return;
            }
            if let Some(command) = self.recent_project_command(&clicked_key) {
                let command_key = command.key.clone();
                self.dispatch_host_command(ctx, command);
                actions.push(EditorAction::RecordConsoleCommand(format!(
                    "menu:{command_key}"
                )));
                self.dispatch_actions(actions);
                return;
            }
            let command_key = match clicked_key.as_str() {
                "undo" => "edit/undo",
                "redo" => "edit/redo",
                "duplicate" => "edit/duplicate",
                "delete" => "edit/delete",
                _ => clicked_key.as_str(),
            };

            if clicked_key == "help/command_palette" {
                self.open_command_picker(ctx);
                self.dispatch_actions(actions);
                return;
            }
            if clicked_key.starts_with("ai/") {
                self.dock_layout.activate_tab_by_key("ai_assistant");
            }
            self.dispatch_host_command(ctx, EditorWorkbenchCommand::new(command_key.to_string()));
            actions.push(EditorAction::RecordConsoleCommand(format!(
                "menu:{command_key}"
            )));
        }
        self.dispatch_actions(actions);
    }
}
