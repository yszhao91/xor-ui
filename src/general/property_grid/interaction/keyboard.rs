//! 原属性表键盘与焦点交互，与指针职责分开。
use super::*;
impl PropertyGrid {
    pub(super) fn handle_grid_keyboard_event(
        &mut self,
        ctx: &mut crate::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        match event {
            _ if event.is_key_down(KeyCode::Delete) && ctx.has_focus(self.id) => {
                if let Some(PropertyGridTarget::Item(section, item)) = self.active_target {
                    let result = self.clear_asset_item(section, item);
                    if result == EventPropagation::Stop {
                        ctx.request_redraw();
                    }
                    return result;
                }
                EventPropagation::Continue
            }
            UiEvent::Keyboard(keyboard)
                if !keyboard.is_down()
                    && matches!(keyboard.key, KeyCode::Enter | KeyCode::Space) =>
            {
                if self.pressed_target.take().is_some() {
                    ctx.request_redraw();
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            _ if event.is_key_down(KeyCode::Enter) || event.is_key_down(KeyCode::Space) => {
                let Some(target) = self.hovered_target.or(self.active_target) else {
                    return EventPropagation::Continue;
                };
                let Some(row) = self.rows().into_iter().find(|row| row.target == target) else {
                    return EventPropagation::Continue;
                };
                let field = row.field_rect.unwrap_or(row.rect);
                if let PropertyGridTarget::Item(section_index, item_index) = target
                    && self
                        .sections
                        .get(section_index)
                        .and_then(|section| section.items.get(item_index))
                        .is_some_and(|item| {
                            item.editor == PropertyEditorKind::Action
                                && !item.disabled
                                && !item.read_only
                                && self.config.editable
                        })
                {
                    self.pressed_target = Some(target);
                }
                let propagation =
                    self.activate_row(row, Point::new(field.x + 4.0, field.y + 4.0), ctx);
                if propagation == EventPropagation::Stop {
                    ctx.request_redraw();
                }
                propagation
            }
            _ if event.is_key_down(KeyCode::Escape) => {
                if self.active_target.is_some() {
                    ctx.request_redraw();
                }
                self.active_target = None;
                self.pressed_target = None;
                EventPropagation::Continue
            }
            UiEvent::Blur(blur) if blur.target_id == self.id.to_string() => {
                let had_active = self.active_target.take().is_some();
                let had_hover = self.hovered_target.take().is_some();
                let had_pressed = self.pressed_target.take().is_some();
                if had_active || had_hover || had_pressed {
                    ctx.request_redraw();
                }
                EventPropagation::Stop
            }
            _ => EventPropagation::Continue,
        }
    }
}
