//! 菜单指针、键盘与级联分支路由。
use super::*;

impl Menu {
    pub(super) fn dispatch_menu_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let runtime_closed = self.synchronize_overlay(ctx);
        if let Some(result) = self.handle_menu_key(ctx, event) {
            return result;
        }
        if let UiEvent::Wheel(wheel) = event
            && let Some(local) = self.transform.event_point_to_local(event)
        {
            let delta = if wheel.wheel_type == crate::core::WheelType::Pixel {
                -wheel.delta_y
            } else {
                -wheel.delta_y * POPUP_ROW_HEIGHT * 3.0
            };
            if self.scroll_panel(local, delta) {
                self.open_menu_overlay(ctx);
                ctx.request_redraw();
                return EventPropagation::Stop;
            }
        }
        match event.pointer_phase() {
            Some(PointerPhase::Move) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    self.hovered_key = None;
                    return EventPropagation::Continue;
                };
                let panels = self.open_panels();
                if let Some(hit) = hit_test(&panels, local) {
                    let hovered_key = hit.item.key.clone();
                    let focused_panel = hit.parent_path.len();
                    let mut open_path = hit.parent_path.clone();
                    if !hit.item.children.is_empty() {
                        open_path.push(hit.item.key.clone());
                    }
                    drop(panels);
                    let path_changed = self.open_path != open_path;
                    self.open_path = open_path;
                    self.scroll_offsets.truncate(self.open_path.len() + 1);
                    self.focused_panel = focused_panel;
                    self.hovered_key = Some(hovered_key);
                    if path_changed {
                        self.open_menu_overlay(ctx);
                    }
                    return EventPropagation::Stop;
                }
                self.hovered_key = self
                    .top_item_at(local)
                    .and_then(|index| self.items.get(index).map(|item| item.key.clone()));
                if self.open_key.is_some()
                    && let Some(index) = self.top_item_at(local)
                {
                    let item = &self.items[index];
                    if !item.children.is_empty()
                        && self.open_key.as_deref() != Some(item.key.as_str())
                    {
                        let key = item.key.clone();
                        self.set_open_key(Some(key));
                        self.open_menu_overlay(ctx);
                    }
                }
                if self.hovered_key.is_some() || self.is_inside_open_dropdown(local) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Down) if event.is_primary_pointer_event(PointerPhase::Down) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };
                self.pressed_key = self
                    .top_item_at(local)
                    .and_then(|index| self.items.get(index).map(|item| item.key.clone()));
                if self.pressed_key.is_some() || self.is_inside_open_dropdown(local) {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Up) if event.is_primary_pointer_event(PointerPhase::Up) => {
                self.pressed_key = None;
                EventPropagation::Continue
            }
            Some(PointerPhase::Click) if event.is_primary_pointer_event(PointerPhase::Click) => {
                let Some(local) = self.transform.event_point_to_local(event) else {
                    return EventPropagation::Continue;
                };

                let panels = self.open_panels();
                if let Some(hit) = hit_test(&panels, local) {
                    let is_branch = !hit.item.children.is_empty();
                    let focused_panel = hit.parent_path.len();
                    let hovered_key = hit.item.key.clone();
                    let mut next_path = hit.parent_path.clone();
                    let clicked = command_key(
                        self.open_key.as_deref().unwrap_or_default(),
                        &hit.parent_path,
                        &hit.item.key,
                    );
                    if is_branch {
                        next_path.push(hit.item.key.clone());
                    }
                    drop(panels);
                    if is_branch {
                        self.open_path = next_path;
                        self.focused_panel = focused_panel;
                        self.hovered_key = Some(hovered_key);
                        self.scroll_offsets.truncate(self.open_path.len() + 1);
                        self.open_menu_overlay(ctx);
                        return EventPropagation::Stop;
                    }
                    self.clicked_key = Some(clicked);
                    self.close_open_menu(ctx);
                    return EventPropagation::Stop;
                }

                if let Some(index) = self.top_item_at(local) {
                    let Some(item) = self.items.get(index) else {
                        return EventPropagation::Continue;
                    };
                    if item.children.is_empty() {
                        self.clicked_key = Some(item.key.clone());
                        self.close_open_menu(ctx);
                    } else if self.open_key.as_deref() == Some(item.key.as_str()) {
                        self.close_open_menu(ctx);
                    } else {
                        let key = item.key.clone();
                        self.set_open_key(Some(key));
                        self.open_menu_overlay(ctx);
                    }
                    self.pressed_key = None;
                    return EventPropagation::Stop;
                }

                let inside_open_dropdown = self.is_inside_open_dropdown(local);
                if inside_open_dropdown {
                    self.pressed_key = None;
                    return EventPropagation::Stop;
                }

                EventPropagation::Continue
            }
            Some(PointerPhase::Leave) => {
                self.hovered_key = None;
                self.pressed_key = None;
                EventPropagation::Continue
            }
            _ => match event {
                _ if event.is_key_down(KeyCode::Escape) => {
                    if runtime_closed {
                        EventPropagation::Stop
                    } else {
                        EventPropagation::Continue
                    }
                }
                _ if event.is_key_down(KeyCode::Tab) => EventPropagation::Continue,
                _ => EventPropagation::Continue,
            },
        }
    }
}
