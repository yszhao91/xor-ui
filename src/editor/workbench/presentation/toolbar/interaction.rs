//! 工作台工具栏事件与既有选择器/宿主命令衔接。
use super::super::super::*;

impl EditorWorkbench {
    /// 原Runtime签发的焦点生命周期先送达原Toolbar或NavRail，隐藏后的Blur也不得丢失。
    pub(in crate::editor::workbench) fn dispatch_toolbar_lifecycle(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> bool {
        if !ctx.is_runtime_focus_lifecycle(event) {
            return false;
        }
        let target = match event {
            UiEvent::Focus(value) => value.target_id.as_str(),
            UiEvent::Blur(value) => value.target_id.as_str(),
            _ => return false,
        };
        if target == self.toolbar.focus_id().to_string() {
            Component::handle_event(&mut self.toolbar, ctx, event);
        } else if target == self.sidebar_tabs.focus_id().to_string() {
            Component::handle_event(&mut self.sidebar_tabs, ctx, event);
        } else {
            return false;
        }
        ctx.request_redraw();
        true
    }

    /// 覆盖层可直接分发给后代；前后处理统一清除工具栏自身状态及工作台悬停投影。
    pub(in crate::editor::workbench) fn reconcile_toolbar_hover(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: Option<&UiEvent>,
    ) {
        if self.mode != WorkbenchMode::Main {
            self.toolbar.clear_hover_state(ctx);
            self.sidebar_toolbar.clear_hover_state(ctx);
            self.sidebar_tabs.clear_hover_state(ctx);
            return;
        }
        let sidebar_outside = event.is_some_and(|event| {
            event.pointer_position().is_some()
                && !self
                    .transform
                    .event_point_to_local(event)
                    .is_some_and(|point| self.sidebar_rect().contains(point))
        });
        if sidebar_outside
            || self.menu.current_open_key().is_some()
            || self.context_menu.is_open()
            || self.command_palette.is_open()
        {
            self.sidebar_toolbar.clear_hover_state(ctx);
            self.sidebar_tabs.clear_hover_state(ctx);
        }
        let outside = event.is_some_and(|event| {
            event.pointer_position().is_some()
                && !self
                    .transform
                    .event_point_to_local(event)
                    .is_some_and(|point| self.presented_toolbar_rect().contains(point))
        });
        if outside
            || self.menu.current_open_key().is_some()
            || self.context_menu.is_open()
            || self.command_palette.is_open()
            || (self.toolbar.hovered_key().is_some()
                && self.read_state(|state| state.hovered_toolbar_key.is_none()))
        {
            self.toolbar.clear_hover_state(ctx);
            if self.with_state(|state| state.hovered_toolbar_key.take().is_some()) {
                ctx.request_redraw();
            }
        }
    }

    pub(in crate::editor::workbench) fn dispatch_toolbar_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        // 可见性与原render_content同源，禁止Detached旧工具栏捕获实际面板点击。
        if self.mode != WorkbenchMode::Main {
            return EventPropagation::Continue;
        }
        // 滚轮没有指针阶段，但仍属于侧栏的空间输入；先交原 ScrollView 消费。
        if event.pointer_phase().is_none()
            && !matches!(event, UiEvent::Wheel(_) | UiEvent::Keyboard(_))
        {
            return EventPropagation::Continue;
        }

        self.synchronize_toolbar_model();
        if self.dispatch_sidebar_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.presented_toolbar_rect().height <= 0.0 {
            // 隐藏后的旧Up/Click只结束原手势；下一真实Down清除原尾屏障。
            let owned = self.toolbar.owns_pointer_release(event);
            if owned || event.is_primary_pointer_event(xor_ui::core::PointerPhase::Down) {
                Component::handle_event(&mut self.toolbar, ctx, event);
                self.toolbar.take_clicked_key();
            }
            return if owned {
                EventPropagation::Stop
            } else {
                EventPropagation::Continue
            };
        }
        if event.pointer_phase().is_none() && !matches!(event, UiEvent::Keyboard(_)) {
            return EventPropagation::Continue;
        }
        let toolbar_rect = self.presented_toolbar_rect();
        let inside = self
            .transform
            .event_point_to_local(event)
            .is_some_and(|point| toolbar_rect.contains(point));
        let propagation = Component::handle_event(&mut self.toolbar, ctx, event);
        let hovered = Self::toolbar_key_from_component(
            toolbar_rect,
            &self.profile,
            self.toolbar.hovered_key(),
        )
        .map(str::to_string);
        let previous = self.read_state(|state| state.hovered_toolbar_key.clone());
        let hover_changed = previous != hovered;
        if hover_changed {
            self.dispatch_action(EditorAction::SetHoveredToolbarKey(hovered));
        }
        let clicked = self.toolbar.take_clicked_key();
        self.apply_toolbar_click(ctx, clicked.as_deref(), toolbar_rect);
        if propagation == EventPropagation::Stop || hover_changed || clicked.is_some() {
            ctx.request_redraw();
        }

        if inside || propagation == EventPropagation::Stop {
            EventPropagation::Stop
        } else {
            EventPropagation::Continue
        }
    }

    /// 顶部和侧边工具消费同一动作入口；创建选择器及编辑上下文不会分叉。
    pub(in crate::editor::workbench) fn apply_toolbar_click(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        clicked: Option<&str>,
        toolbar_rect: Rect,
    ) {
        if let Some(category) = clicked.and_then(|key| key.strip_prefix("ribbon/category/")) {
            if self.profile.tool_shelf_menu_keys.contains(&category) {
                let profile = self.profile;
                self.with_state(|state| {
                    state.ribbon_category = category.into();
                    if let Some(menu) = Self::menu_items_for_state(state, &profile)
                        .iter()
                        .find(|menu| menu.key == category)
                    {
                        state
                            .command_shelf
                            .select_category(Some(menu.label.clone()));
                    }
                });
                self.synchronize_toolbar_model();
                ctx.clear_focus();
            }
        } else if let Some(group) = clicked.and_then(|key| key.strip_prefix("ribbon/group/")) {
            self.open_command_picker(ctx);
            self.command_palette.set_query(group);
        } else if let Some(command) = clicked.and_then(|key| key.strip_prefix("ribbon/command/")) {
            self.apply_menu_result(ctx, Some(command.into()), None);
            self.synchronize_toolbar_model();
        } else if let Some(mode) = clicked.and_then(super::camera::mode) {
            self.with_state(|state| {
                state.camera_drag = (state.camera_drag != Some(mode)).then_some(mode);
                state.host_commands.push(EditorWorkbenchCommand::new(
                    state.camera_drag.unwrap_or("camera/drag/off"),
                ));
            });
            self.synchronize_toolbar_model();
            ctx.clear_focus();
        } else if clicked == Some("window_play") {
            self.dispatch_action(EditorAction::QueueHostCommand(EditorWorkbenchCommand::new(
                "runtime/window",
            )));
            ctx.clear_focus();
        } else if clicked == Some("catalog/toggle") {
            self.show_asset_catalog(true);
            ctx.clear_focus();
        } else if clicked == Some("window/show/tools") {
            self.show_panel("tools");
            ctx.clear_focus();
        } else if clicked.is_some_and(|key| self.apply_workspace_command(key)) {
            ctx.clear_focus();
            self.synchronize_workspace_toolbar();
        } else if clicked == Some("toolbar/overflow") {
            self.open_command_picker(ctx);
        } else if clicked.is_some_and(|key| {
            let command = self.profile.interaction.create_object_command;
            !command.is_empty()
                && layout::toolbar_buttons_for_width(toolbar_rect.width, &self.profile)
                    .iter()
                    .any(|spec| spec.key == key && spec.command_key == Some(command))
        }) {
            // 创建入口先选择模板，成功后沿用现有带强类型参数的宿主命令。
            self.open_object_picker(ctx);
        } else if let Some(clicked_key) = clicked
            && let Some(action) =
                Self::toolbar_action_for_key(toolbar_rect, clicked_key, &self.profile)
        {
            self.dispatch_action(action);
            self.synchronize_toolbar_model();
        }
    }
}
