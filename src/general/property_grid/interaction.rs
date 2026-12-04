//! 属性表原指针、焦点、输入与数值拖动事件路由。
use super::*;
mod keyboard;
mod text_edit;

impl PropertyGrid {
    pub(super) fn handle_grid_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        self.sync_color_rect();
        if self.handle_color_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        self.sync_select_rect();
        if self.handle_select_event(ctx, event) == EventPropagation::Stop {
            return EventPropagation::Stop;
        }
        if self.handle_scrollbar_event(ctx, event) {
            return EventPropagation::Stop;
        }
        if self.drag.is_some() {
            if event.is_key_down(KeyCode::Escape) {
                let point = self
                    .drag
                    .as_ref()
                    .map(|drag| drag.start_point)
                    .unwrap_or_default();
                return self
                    .finish_numeric_drag(point, true, ctx)
                    .unwrap_or(EventPropagation::Stop);
            }
            if event.is_pointer_event(PointerPhase::Move) {
                let Some(point) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Stop;
                };
                self.update_numeric_drag(point, ctx);
                return EventPropagation::Stop;
            }
            if event.is_primary_pointer_event(PointerPhase::Click)
                || event.is_primary_pointer_event(PointerPhase::Up)
            {
                let point = self
                    .transform
                    .event_point_to_local(event)
                    .or_else(|| self.drag.as_ref().map(|drag| drag.start_point))
                    .unwrap_or_default();
                return self
                    .finish_numeric_drag(point, false, ctx)
                    .unwrap_or(EventPropagation::Stop);
            }
        }

        if self.edit.is_some() {
            if let Some(result) = self.dispatch_inline_edit_command(ctx, event) {
                return result;
            }
            // 输入菜单可位于字段之外，仍归同一草稿会话；不能先执行 Enter 提交或 Esc 销毁。
            if self
                .edit
                .as_ref()
                .is_some_and(|edit| edit.input.text_context_menu_is_open())
            {
                let propagation =
                    Component::handle_event(&mut self.edit.as_mut().unwrap().input, ctx, event);
                if propagation == EventPropagation::Stop {
                    return propagation;
                }
            }
            if event.is_key_down(KeyCode::Escape) {
                self.edit = None;
                self.last_error = None;
                ctx.request_focus(self.id);
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
            if event.is_key_down(KeyCode::Enter) {
                self.commit_edit();
                ctx.request_focus(self.id);
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
            if event.is_key_down(KeyCode::Up) || event.is_key_down(KeyCode::Down) {
                let direction = if event.is_key_down(KeyCode::Up) {
                    1.0
                } else {
                    -1.0
                };
                if self.adjust_edit_value(direction) {
                    ctx.request_redraw();
                    return EventPropagation::Stop;
                }
            }

            let pointer_inside_editor = event.pointer_position().is_some_and(|point| {
                self.edit
                    .as_ref()
                    .is_some_and(|edit| edit.input.hit_test(point.x, point.y))
            });
            if pointer_inside_editor
                || matches!(
                    event,
                    UiEvent::Text(_) | UiEvent::Ime(_) | UiEvent::Clipboard(_)
                )
                || matches!(event, UiEvent::Keyboard(_))
                || matches!(event, UiEvent::Focus(_) | UiEvent::Blur(_))
            {
                let propagation = {
                    let edit = self.edit.as_mut().expect("edit state checked above");
                    Component::handle_event(&mut edit.input, ctx, event)
                };
                let input_id = self.edit.as_ref().map(|edit| edit.input.id());
                let edit_lost_focus = matches!(event,UiEvent::Blur(blur)
                    if input_id.is_some_and(|id|blur.target_id==id.to_string())
                    || (blur.target_id==self.id.to_string() && ctx.focused()!=input_id));
                // Grid→内联Input仅是原编辑范围内的焦点交接，不能提交/销毁新捕获的Input。
                // 只有该Input真正失焦，或Grid焦点离开整个编辑范围时才结束编辑。
                if edit_lost_focus {
                    self.commit_edit();
                }
                if propagation == EventPropagation::Stop || pointer_inside_editor {
                    return EventPropagation::Stop;
                }
            }

            if event.is_primary_pointer_event(PointerPhase::Click) && !pointer_inside_editor {
                self.commit_edit();
                if self.edit.is_some() {
                    ctx.request_redraw();
                    return EventPropagation::Stop;
                }
            }
        }

        if let UiEvent::Wheel(wheel) = event
            && self
                .transform
                .world_point_to_local(wheel.position)
                .is_some_and(|point| self.local_bounds().contains(point))
        {
            self.edit = None;
            // 原生鼠标报告行数，触控板报告逻辑像素；混用会使一格滚轮只移动1px。
            let delta = match wheel.wheel_type {
                crate::core::WheelType::Line => wheel.delta_y * self.config.row_height,
                crate::core::WheelType::Pixel => wheel.delta_y,
                crate::core::WheelType::Page => wheel.delta_y * self.size.1,
            };
            self.scroll_offset -= delta;
            self.clamp_scroll();
            ctx.request_redraw();
            return EventPropagation::Stop;
        }

        if event.is_pointer_button_event(PointerPhase::Down, crate::PointerButton::Right)
            && let Some(local) = self.transform.event_point_to_local(event)
            && let Some(row) = self.row_at_local_point(local)
            && self.begin_text_pointer_edit(row, local, ctx, event)
        {
            return EventPropagation::Stop;
        }
        match event.pointer_phase() {
            Some(PointerPhase::Move) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                let previous = self.hovered_target;
                let row = self.row_at_local_point(local);
                let over_numeric_field = row.as_ref().is_some_and(|row| {
                    let PropertyGridTarget::Item(section_index, item_index) = row.target else {
                        return false;
                    };
                    let Some(item) = self
                        .sections
                        .get(section_index)
                        .and_then(|section| section.items.get(item_index))
                    else {
                        return false;
                    };
                    row.field_rect.is_some_and(|field| field.contains(local))
                        && !item.disabled
                        && !item.read_only
                        && matches!(
                            item.editor_kind(),
                            PropertyEditorKind::Number | PropertyEditorKind::Vector
                        )
                        && !item.value.is_mixed()
                });
                if over_numeric_field {
                    ctx.set_cursor(CursorIcon::ResizeHorizontal);
                } else if let Some(row) = row.as_ref()
                    && let PropertyGridTarget::Item(section_index, item_index) = row.target
                    && let Some(item) = self
                        .sections
                        .get(section_index)
                        .and_then(|section| section.items.get(item_index))
                    && item.editor == PropertyEditorKind::Action
                {
                    ctx.set_cursor(
                        if item.disabled || item.read_only || !self.config.editable {
                            CursorIcon::NotAllowed
                        } else {
                            CursorIcon::Pointer
                        },
                    );
                }
                if self.set_hover_from_local_point(local) {
                    if previous != self.hovered_target {
                        ctx.request_redraw();
                    }
                    EventPropagation::Stop
                } else {
                    if previous.is_some() {
                        ctx.request_redraw();
                    }
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Down) if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                let Some(row) = self.row_at_local_point(local) else {
                    return EventPropagation::Continue;
                };
                if self.begin_text_pointer_edit(row, local, ctx, event) {
                    return EventPropagation::Stop;
                }
                if self.begin_numeric_drag(row, local, ctx) {
                    return EventPropagation::Stop;
                }
                self.active_target = Some(row.target);
                self.pressed_target = match row.target {
                    PropertyGridTarget::Item(section_index, item_index)
                        if self
                            .sections
                            .get(section_index)
                            .and_then(|section| section.items.get(item_index))
                            .is_some_and(|item| {
                                item.editor == PropertyEditorKind::Action
                                    && !item.disabled
                                    && !item.read_only
                                    && self.config.editable
                            }) =>
                    {
                        Some(row.target)
                    }
                    _ => None,
                };
                ctx.request_redraw();
                EventPropagation::Stop
            }
            Some(PointerPhase::Up) if event.is_primary_pointer_event(PointerPhase::Up) => {
                if self.pressed_target.take().is_some() {
                    ctx.request_redraw();
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Click) if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                let Some(row) = self.row_at_local_point(local) else {
                    return EventPropagation::Continue;
                };
                ctx.request_focus(self.id);
                let propagation = self.activate_row(row, local, ctx);
                if propagation == EventPropagation::Stop {
                    ctx.request_redraw();
                }
                propagation
            }
            Some(PointerPhase::Leave) => {
                if self.hovered_target.is_some() {
                    ctx.request_redraw();
                }
                self.hovered_target = None;
                EventPropagation::Continue
            }
            _ => self.handle_grid_keyboard_event(ctx, event),
        }
    }
}
