//! 工作台事件优先级与Canvas命中路由。
use super::super::*;
#[path = "events/canvas_tail.rs"]
mod canvas_tail;
mod dock;
mod selection;
mod text_menu;
mod workspace_keys;
impl EditorWorkbench {
    pub(super) fn route_workbench_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        if self.game_exclusive {
            return self.dispatch_game_canvas_event(ctx, event);
        }
        if self.dispatch_project_inline(ctx, event) {
            return EventPropagation::Stop;
        }
        if self.dispatch_chat_editor_key(ctx, event) {
            return EventPropagation::Stop;
        }
        self.clear_inspector_hover_before_routing(ctx, event);
        self.reconcile_viewport_chrome_hover(ctx, event);
        if self.asset_picker.is_open() {
            Component::handle_event(&mut self.asset_picker, ctx, event);
            self.reconcile_asset_picker(ctx);
            return EventPropagation::Stop;
        }
        self.reconcile_toolbar_hover(ctx, Some(event));
        let local_event = event
            .pointer_position()
            .and_then(|_| self.event_to_local(event));
        if let Some(local_event) = local_event.as_ref()
            && (event.is_pointer_event(xor_ui::core::PointerPhase::Move)
                || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Down)
                || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Up)
                || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Click))
        {
            // 上层菜单打开时清理下层面板hover，避免重叠悬停。
            let menu_open = self.visible_menu_open();
            if menu_open {
                self.clear_owned_panel_hover(ctx);
            } else {
                self.update_panel_hover(ctx, local_event);
            }
        }
        if self.document_close_dialog.is_open()
            && self.dispatch_document_close_event(ctx, event) == EventPropagation::Stop
        {
            return EventPropagation::Stop;
        }
        if self.prompt_dialog.is_open()
            && self.dispatch_prompt_event(ctx, event) == EventPropagation::Stop
        {
            return EventPropagation::Stop;
        }
        if self.picker.is_open() && self.dispatch_picker_event(ctx, event) == EventPropagation::Stop
        {
            return EventPropagation::Stop;
        }
        if self.command_palette.is_open()
            && self.dispatch_command_palette_event(ctx, event) == EventPropagation::Stop
        {
            return EventPropagation::Stop;
        }

        if !self.visible_menu_open()
            && self.dispatch_text_context_event(ctx, event) == EventPropagation::Stop
        {
            return EventPropagation::Stop;
        }
        if (self.context_menu.is_open()
            || event.is_pointer_button_event(
                xor_ui::core::PointerPhase::Down,
                xor_ui::core::PointerButton::Right,
            )
            || event.is_pointer_button_event(
                xor_ui::core::PointerPhase::Click,
                xor_ui::core::PointerButton::Right,
            )
            || event.is_pointer_button_event(
                xor_ui::core::PointerPhase::Up,
                xor_ui::core::PointerButton::Right,
            )
            || (self.context_pointer.is_some()
                && event.is_pointer_event(xor_ui::core::PointerPhase::Move)))
            && self.dispatch_context_menu_event(ctx, event) == EventPropagation::Stop
        {
            return EventPropagation::Stop;
        }

        // 已打开菜单拥有导航输入；属性编辑不能拦截上层菜单的方向键和确认键。
        let menu_open = self.visible_menu_open();
        if menu_open && self.dispatch_menu_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if !menu_open && self.dispatch_workspace_tabs(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        // Select弹层可能越过Inspector面板，仍须先于Dock标签、视口装饰等正文控件。
        if self.read_state(|s| s.project_directory.is_open)
            && self.dispatch_project_search_event(ctx, event) == EventPropagation::Stop
        {
            return EventPropagation::Stop;
        }
        if self.dispatch_ai_header_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.dispatch_ai_completion_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        let inspector_popup_hit = event.pointer_position().is_some_and(|point| {
            self.read_state(|state| {
                state
                    .selected_inspector()
                    .property_popup_contains_world_point(point)
            })
        });
        if inspector_popup_hit
            && self.dispatch_inspector_event(ctx, event) == EventPropagation::Stop
        {
            return EventPropagation::Stop;
        }

        // Inspector 内联输入必须先于菜单快捷键和工具栏处理文本事件，否则
        // Ctrl+A、Delete 等编辑键会被解释为工作台命令，破坏属性编辑事务。
        let inspector_input_priority = !menu_open
            && matches!(
                event,
                UiEvent::Keyboard(_)
                    | UiEvent::Text(_)
                    | UiEvent::Ime(_)
                    | UiEvent::Clipboard(_)
                    | UiEvent::Edit(_)
            )
            && self.read_state(|state| {
                state.inspector_edit_request.is_some()
                    || state.selected_inspector().text_input_is_active()
            });
        if inspector_input_priority
            && self.dispatch_inspector_event(ctx, event) == EventPropagation::Stop
        {
            return EventPropagation::Stop;
        }

        // 正文选区拥有捕获后的Move/Up与复制键，跨越Dock边界不能触发布局拖动。
        if !menu_open && self.dispatch_tool_shelf_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if !menu_open && self.dispatch_transcript_selection(ctx, event) {
            ctx.request_redraw();
            return EventPropagation::Stop;
        }

        // 飞行物理键由原Native Owner消费，不将W/E/A/Q误派发为工具或FrameAll。
        if self.scene_navigation_owns_keys(ctx, event) {
            return EventPropagation::Continue;
        }
        // 已打开的模态/文本输入先处理；游戏焦点的普通键不触发菜单作者快捷键。
        if matches!(event, UiEvent::Keyboard(_) | UiEvent::Text(_))
            && self.focused_canvas_id(ctx.focused()).as_deref() == Some("xor-editor-game")
            && self.menu.current_open_key().is_none()
            && !self.context_menu.is_open()
        {
            return EventPropagation::Continue;
        }
        // 菜单拥有模态输入优先级。
        if !menu_open && self.dispatch_menu_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.dispatch_window_chrome(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if !menu_open && self.dispatch_text_document_event(ctx, event) {
            return EventPropagation::Stop;
        }
        if !menu_open && self.dispatch_project_browser_event(ctx, event) {
            return EventPropagation::Stop;
        }
        if self.dispatch_workspace_key(ctx, event) {
            return EventPropagation::Stop;
        }

        if self.dispatch_tool_scroll_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.dispatch_row_scroll_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.dispatch_collection_scroll_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.dispatch_toolbar_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }

        // 视口装饰层必须先于 Dock 和 Canvas；按钮按下不能启动场景拖动。
        if self.dispatch_scene_chrome_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }

        if event.is_pointer_event(xor_ui::core::PointerPhase::Move)
            || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Down)
            || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Up)
            || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Click)
        {
            let Some(local_event) = local_event.as_ref() else {
                return EventPropagation::Continue;
            };
            if self.dispatch_asset_drag_event(ctx, local_event) == EventPropagation::Stop {
                return EventPropagation::Stop;
            }
        }

        if self.dispatch_dock_event(ctx, event) {
            return EventPropagation::Stop;
        }

        if self.dispatch_hierarchy_search_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.dispatch_project_search_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.dispatch_output_log_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.dispatch_terminal_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.dispatch_console_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.dispatch_ai_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.dispatch_tool_panel_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if !inspector_input_priority
            && self.dispatch_inspector_event(ctx, event) == EventPropagation::Stop
        {
            return EventPropagation::Stop;
        }

        if self.read_state(|state| {
            state.console_input.focused
                || state.hierarchy_search.focused
                || state.output_log_search.focused
                || state.project_search.focused
                || state.ai_input.focused
                || state
                    .tool_panel_sessions
                    .values()
                    .any(|session| session.inputs.values().any(|input| input.focused))
        }) && (event.is_primary_pointer_event(xor_ui::core::PointerPhase::Down)
            || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Click))
        {
            ctx.clear_focus();
        }

        if self.dispatch_game_canvas_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        match event {
            UiEvent::Keyboard(keyboard) => {
                let propagation = self.handle_keyboard_event(ctx, keyboard);
                if propagation == EventPropagation::Stop {
                    ctx.request_redraw();
                }
                return propagation;
            }
            UiEvent::Text(text) => {
                let propagation = self.handle_text_shortcut(ctx, text);
                if propagation == EventPropagation::Stop {
                    ctx.request_redraw();
                    return propagation;
                }
            }
            _ if event.is_pointer_event(xor_ui::core::PointerPhase::Leave) => {
                return EventPropagation::Continue;
            }
            _ => {}
        }

        self.route_canvas_tail(ctx, event, local_event.as_ref())
    }
}
