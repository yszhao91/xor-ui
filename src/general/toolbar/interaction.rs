//! 工具栏按压、释放与取消；只在同一有效条目上完成动作。
use super::*;

impl Toolbar {
    pub(super) fn handle_toolbar_event(
        &mut self,
        ctx: &mut crate::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        match event.pointer_phase() {
            Some(PointerPhase::Move) => {
                let hovered = self
                    .transform
                    .event_point_to_local(event)
                    .and_then(|point| self.item_key_at_local_point(point, true));
                // 提示资格变化单独通知；键仍仅在实际hover变化时拥有化。
                let allow_tooltips = self.pressed_key.is_none();
                let tooltip_changed = self.config.show_tooltips
                    && self.tooltip_key() != hovered.filter(|_| allow_tooltips);
                let hover_changed = self.hovered_key.as_deref() != hovered;
                if hover_changed {
                    self.hovered_key = hovered.map(str::to_owned);
                }
                if hover_changed || tooltip_changed {
                    ctx.request_redraw();
                }
                self.keyboard_hint = false;
                self.tooltips_allowed = allow_tooltips;
                if self.hovered_key.is_some() {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Down) if event.is_primary_pointer_event(PointerPhase::Down) => {
                // 原按压资格同时抑制提示；按住时Move/Focus不能重新打开。
                self.tooltips_allowed = false;
                self.completed_press_key = None;
                self.pressed_key = self.item_key_at_event(event);
                if self.config.keyboard_navigation
                    && let Some(key) = self.pressed_key.clone()
                {
                    self.focused_key = Some(key);
                    self.keyboard_hint = false;
                    ctx.request_focus(self.focus_id);
                }
                ctx.request_redraw();
                if self.pressed_key.is_some() {
                    EventPropagation::Stop
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Up) if event.is_primary_pointer_event(PointerPhase::Up) => {
                let key = self.item_key_at_event(event);
                let pressed = self.pressed_key.take();
                // 释放结束原Down手势，错位取消也必须保留尾Click屏障。
                if let Some(pressed) = &pressed {
                    self.completed_press_key = Some(pressed.clone());
                }
                ctx.request_redraw();
                match key {
                    Some(key) if pressed.as_ref() == Some(&key) => self.activate_key(key),
                    _ if self.completed_press_key.is_some() => EventPropagation::Stop,
                    _ => EventPropagation::Continue,
                }
            }
            Some(PointerPhase::Click) if event.is_primary_pointer_event(PointerPhase::Click) => {
                if self.config.show_tooltips && self.tooltip_key().is_some() {
                    ctx.request_redraw();
                }
                self.tooltips_allowed = false;
                let pressed = self.pressed_key.take();
                // Up已结束的同一手势不能在宿主重排后触发另一个新条目。
                if self.completed_press_key.take().is_some() {
                    return EventPropagation::Stop;
                }
                if let Some(key) = self.item_key_at_event(event) {
                    if pressed.as_ref().is_some_and(|pressed| pressed != &key) {
                        return EventPropagation::Stop;
                    }
                    if self.config.keyboard_navigation {
                        self.focused_key = Some(key.clone());
                        self.keyboard_hint = false;
                        ctx.request_focus(self.focus_id);
                    }
                    self.activate_key(key)
                } else {
                    EventPropagation::Continue
                }
            }
            Some(PointerPhase::Leave) => {
                self.clear_hover_state(ctx);
                EventPropagation::Continue
            }
            // 未注册键盘焦点的工具栏不能仅因悬停抢走宿主的 Enter/Space。
            _ => EventPropagation::Continue,
        }
    }
}
