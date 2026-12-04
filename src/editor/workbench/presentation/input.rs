//! Console 与 Inspector 的持久输入事件分发。

use super::super::*;

impl EditorWorkbench {
    /// 指针位于 Inspector 之外时先清理其瞬态 hover，再允许菜单、Dock 等高层消费事件。
    ///
    /// 工作台使用手动复合分发；如果只依赖末尾的 Inspector 分支，前面的菜单或 Dock
    /// 提前返回后会留下旧行高亮，看起来就像相隔很远的面板同时命中。
    pub(in crate::editor::workbench) fn clear_inspector_hover_before_routing(
        &self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) {
        let should_clear = if event.is_pointer_event(xor_ui::core::PointerPhase::Leave) {
            true
        } else if event.is_pointer_event(xor_ui::core::PointerPhase::Move) {
            let Some(content_rect) = self.inspector_content_rect() else {
                return;
            };
            let enabled = self.read_state(|state| state.inspector_component_action_enabled());
            let property_rect =
                panels::inspector::property_grid_rect_with_component_action(content_rect, enabled);
            self.transform
                .event_point_to_local(event)
                .is_none_or(|point| !property_rect.contains(point))
        } else {
            false
        };
        if should_clear {
            self.with_state(|state| {
                xor_ui::core::clear_component_hover_subtree(state.selected_inspector_mut(), ctx);
            });
        }
    }

    pub(in crate::editor::workbench) fn console_content_rect(&self) -> Option<Rect> {
        self.dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(panel_id, panel_rect)| {
                (panel_id == "console").then(|| Self::dock_content_rect(panel_rect))
            })
    }

    pub(in crate::editor::workbench) fn dispatch_console_event(
        &self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let Some(rect) = self.console_content_rect() else {
            return EventPropagation::Continue;
        };
        let parent_world = self.transform.world_transform;
        self.with_state(|state| {
            panels::configure_console_input(&mut state.console_input, rect);
            state.console_input.update_transform(&parent_world);
            Component::handle_event(&mut state.console_input, ctx, event)
        })
    }

    pub(in crate::editor::workbench) fn dispatch_output_log_event(
        &self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let Some(rect) = self
            .dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(panel_id, panel_rect)| {
                (panel_id == "output_log").then(|| Self::dock_content_rect(panel_rect))
            })
        else {
            return EventPropagation::Continue;
        };
        let parent_world = self.transform.world_transform;
        self.with_state(|state| {
            panels::configure_output_log_search(&mut state.output_log_search, rect);
            state.output_log_search.update_transform(&parent_world);
            let previous = state.output_log_search.value().to_string();
            let propagation = Component::handle_event(&mut state.output_log_search, ctx, event);
            if state.output_log_search.value() != previous {
                state.output_log.reset_scroll();
            }
            propagation
        })
    }

    pub(in crate::editor::workbench) fn inspector_content_rect(&self) -> Option<Rect> {
        self.dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(panel_id, panel_rect)| {
                (panel_id == "inspector").then(|| Self::dock_content_rect(panel_rect))
            })
    }

    /// 在宿主模型完成提交后激活排队的 Inspector 编辑请求。
    ///
    /// 该阶段由运行时状态同步调用，不依赖下一次指针或键盘事件，因此原生窗口
    /// 能在用户开始输入前建立稳定焦点和文本输入上下文。
    pub(in crate::editor::workbench) fn activate_pending_inspector_edit(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
    ) -> bool {
        self.synchronize_file_inspector();
        if self.read_state(|s| s.file_inspector.is_some()) {
            return false;
        }
        let Some(content_rect) = self.inspector_content_rect() else {
            return false;
        };
        let component_insertion_enabled =
            self.read_state(|state| state.inspector_component_action_enabled());
        let property_rect = panels::inspector::property_grid_rect_with_component_action(
            content_rect,
            component_insertion_enabled,
        );
        let parent_world = self.transform.world_transform;
        self.with_state(|state| {
            let Some(property_key) = state.inspector_edit_request.clone() else {
                return false;
            };
            let inspector = state.selected_inspector_mut();
            panels::inspector::configure_property_grid(inspector, property_rect);
            inspector.update_transform(&parent_world);
            if !inspector.begin_property_edit(&property_key, ctx) {
                return false;
            }
            state.inspector_edit_request = None;
            ctx.request_redraw();
            true
        })
    }

    /// 使用与事件分发一致的布局和变换返回 Inspector 字段世界矩形。
    #[cfg(test)]
    pub(in crate::editor::workbench) fn inspector_property_field_world_rect(
        &mut self,
        property_key: &str,
    ) -> Option<Rect> {
        let content_rect = self.inspector_content_rect()?;
        let component_insertion_enabled =
            self.read_state(|state| state.inspector_component_action_enabled());
        let property_rect = panels::inspector::property_grid_rect_with_component_action(
            content_rect,
            component_insertion_enabled,
        );
        let parent_world = self.transform.world_transform;
        self.with_state(|state| {
            let inspector = state.selected_inspector_mut();
            panels::inspector::configure_property_grid(inspector, property_rect);
            inspector.update_transform(&parent_world);
            inspector.property_field_world_rect(property_key)
        })
    }

    pub(in crate::editor::workbench) fn dispatch_inspector_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        // 完整运行时会在事件前的 reconcile 阶段处理请求；直接嵌入或组件级测试
        // 可能绕过运行时，因此这里保留幂等兜底。
        self.synchronize_file_inspector();
        if self.read_state(|s| s.file_inspector.is_some()) {
            return EventPropagation::Continue;
        }
        let requested_edit_started = self.activate_pending_inspector_edit(ctx);
        let Some(content_rect) = self.inspector_content_rect() else {
            return EventPropagation::Continue;
        };
        if !self.read_state(|s| s.has_inspector_content()) {
            return EventPropagation::Continue;
        }
        let inspector_popup_hit = event.pointer_position().is_some_and(|point| {
            self.read_state(|state| {
                state
                    .selected_inspector()
                    .property_popup_contains_world_point(point)
            })
        });
        let keyboard_event = matches!(event, UiEvent::Keyboard(_));

        let component_insertion_enabled =
            self.read_state(|state| state.inspector_component_action_enabled());
        // 下拉选项可覆盖面板页脚，真实弹层命中必须优先于底层添加组件按钮。
        if !inspector_popup_hit
            && component_insertion_enabled
            && event.is_primary_pointer_event(xor_ui::core::PointerPhase::Click)
        {
            let Some(local_point) = self.transform.event_point_to_local(event) else {
                return EventPropagation::Continue;
            };
            if panels::inspector::add_component_rect(content_rect).contains(local_point) {
                self.open_component_picker(ctx);
                return EventPropagation::Stop;
            }
        }

        let property_rect = panels::inspector::property_grid_rect_with_component_action(
            content_rect,
            component_insertion_enabled,
        );
        let pointer_inside = event
            .pointer_position()
            .and_then(|_| self.transform.event_point_to_local(event))
            .is_none_or(|point| property_rect.contains(point));
        let parent_world = self.transform.world_transform;
        if requested_edit_started && event.pointer_position().is_some() && !pointer_inside {
            return EventPropagation::Continue;
        }
        self.with_state(|state| {
            // 程序化 Inspector 编辑是一次显式焦点转移，不能被控制台或日志搜索框
            // 遗留的 focused 状态拦截。没有编辑请求时仍保持原有输入隔离。
            let inspector_owns_input = state.inspector_edit_request.is_some()
                || state.selected_inspector().text_input_is_active();
            if !inspector_owns_input
                && (state.console_input.focused || state.output_log_search.focused)
            {
                return EventPropagation::Continue;
            }

            let entity_id = state.selected_entity_id.clone();
            let (propagation, changed, command, inspector_text_input_active) = {
                let inspector = state.selected_inspector_mut();
                panels::inspector::configure_property_grid(inspector, property_rect);
                inspector.update_transform(&parent_world);
                let propagation = Component::handle_event(inspector, ctx, event);
                let changed = inspector.take_changed();
                let command = inspector
                    .take_last_command()
                    .unwrap_or_else(|| "property_update".to_string());
                let text_input_active = inspector.text_input_is_active();
                (propagation, changed, command, text_input_active)
            };

            if changed {
                state.mark_inspector_update(command.clone());
                state.record_console_command(format!("inspector:{entity_id}/{command}"));
            }
            if keyboard_event && inspector_text_input_active {
                return EventPropagation::Stop;
            }
            if pointer_inside
                || inspector_popup_hit
                || state.selected_inspector().property_popup_is_open()
            {
                propagation
            } else {
                // Inspector 可在失焦时提交编辑，但不能吞掉目标面板的同一次点击。
                EventPropagation::Continue
            }
        })
    }
}
