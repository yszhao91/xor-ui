//! 菜单输入消费与滚动，避免打开菜单时模型仍响应鼠标或快捷键。

use super::*;

impl ContextMenu {
    pub(super) fn handle_popup_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let runtime_closed = self.synchronize_overlay(ctx);
        if self.consume_opening_release(event) {
            return EventPropagation::Stop;
        }
        if self.config.trigger_on_right_click
            && (event.is_pointer_button_event(PointerPhase::Click, PointerButton::Right)
                || event.is_pointer_button_event(PointerPhase::Down, PointerButton::Right))
            && let Some(point) = self.transform.event_point_to_local(event)
        {
            self.open_at_runtime(ctx, point);
            ctx.request_redraw();
            return EventPropagation::Stop;
        }
        if !self.open {
            return if runtime_closed && event.is_key_down(KeyCode::Escape) {
                EventPropagation::Stop
            } else {
                EventPropagation::Continue
            };
        }
        if let UiEvent::Wheel(wheel) = event {
            if let Some(point) = self.transform.event_point_to_local(event) {
                let delta = match wheel.wheel_type {
                    crate::core::WheelType::Pixel => -wheel.delta_y,
                    _ => -wheel.delta_y * self.config.item_height * 3.0,
                };
                self.scroll_menu(point, delta);
                ctx.request_redraw();
            }
            return EventPropagation::Stop;
        }
        if event.is_key_down(KeyCode::Escape) || event.is_key_down(KeyCode::Tab) {
            self.close_popup(ctx);
            ctx.request_redraw();
            return if event.is_key_down(KeyCode::Tab) {
                EventPropagation::Continue
            } else {
                EventPropagation::Stop
            };
        }
        if event.is_key_down(KeyCode::Down) {
            self.move_keyboard_selection(1, None);
        } else if event.is_key_down(KeyCode::Up) {
            self.move_keyboard_selection(-1, None);
        } else if event.is_key_down(KeyCode::Home) {
            self.move_keyboard_selection(1, Some(false));
        } else if event.is_key_down(KeyCode::End) {
            self.move_keyboard_selection(-1, Some(true));
        } else if event.is_key_down(KeyCode::Right) {
            self.enter_keyboard_submenu();
        } else if event.is_key_down(KeyCode::Left) {
            self.leave_keyboard_submenu();
        } else if event.is_key_down(KeyCode::Enter) || event.is_key_down(KeyCode::Space) {
            // 菜单可能由同一次Enter/Space打开；repeat不能顺带确认首项。
            if matches!(event, UiEvent::Keyboard(key) if key.repeat) {
                return EventPropagation::Stop;
            }
            let result = self.activate_keyboard_selection(ctx);
            ctx.request_redraw();
            return result;
        } else if let Some(phase) = event.pointer_phase() {
            let Some(point) = self.transform.event_point_to_local(event) else {
                return EventPropagation::Stop;
            };
            match phase {
                PointerPhase::Move => {
                    let previous = self.selection_path.clone();
                    self.update_hover(point);
                    if previous != self.selection_path {
                        ctx.request_redraw();
                    }
                }
                PointerPhase::Down => {
                    if !self.inside_menu_area(point) {
                        self.close_popup(ctx);
                        ctx.request_redraw();
                    }
                }
                PointerPhase::Click if event.is_primary_pointer_event(PointerPhase::Click) => {
                    if !self.inside_menu_area(point) {
                        self.close_popup(ctx);
                    } else if let Some((depth, index)) = self.item_at(point) {
                        let result = self.activate_item(ctx, depth, index);
                        ctx.request_redraw();
                        return result;
                    }
                    ctx.request_redraw();
                }
                _ => {}
            }
            return EventPropagation::Stop;
        } else {
            return EventPropagation::Stop;
        }
        ctx.request_redraw();
        EventPropagation::Stop
    }
}
