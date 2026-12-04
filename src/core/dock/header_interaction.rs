//! 标题按钮的单次按下/释放事务；沿原捕获、几何及命令队列执行。
use super::*;
use crate::core::{EventCtx, WindowEvent};

impl DockLayout {
    fn header_press_at(&self, point: Point) -> Option<HeaderPress> {
        let (panel, index) = self.header_action_at(point)?;
        let original = self.panel(&panel)?;
        let panel_bounds = self.panel_rect(&panel)?;
        let actions = self.header_buttons(original, panel_bounds);
        let (bounds, action) = actions.get(index)?;
        Some(HeaderPress {
            tab: original
                .tabs
                .get(original.active_tab)
                .map_or_else(String::new, |tab| tab.key.clone()),
            container: original.container.clone(),
            tab_instance: original
                .tabs
                .get(original.active_tab)
                .map(PanelTab::instance_id),
            command: action.command,
            source_token: action.source_token,
            bounds: *bounds,
            panel_bounds,
            maximized: self.maximized_panel.as_deref() == Some(panel.as_str()),
            panel,
        })
    }

    pub(super) fn cancel_header_press(&mut self, ctx: &mut EventCtx) -> bool {
        let changed = self.header_pressed.take().is_some();
        if changed {
            ctx.release_pointer(self.interaction_id);
            ctx.request_redraw();
        }
        changed
    }

    pub(super) fn dispatch_header_event(
        &mut self,
        ctx: &mut EventCtx,
        event: &UiEvent,
    ) -> Option<EventPropagation> {
        if matches!(event, UiEvent::Window(WindowEvent::Unfocused))
            || ((event.is_pointer_event(PointerPhase::Down)
                || event.is_pointer_event(PointerPhase::Up))
                && event.pointer_button() != Some(crate::core::PointerButton::Left))
        {
            self.cancel_header_press(ctx);
            return None;
        }
        let point = event.pointer_position()?;
        if event.is_primary_pointer_event(PointerPhase::Down) {
            self.cancel_header_press(ctx);
            let press = self.header_press_at(point)?;
            self.header_pressed = Some(press);
            // 标题动作不改变正文焦点；捕获让移出窗口或释放始终交给同一所有者。
            if let Some(focus) = ctx.focused() {
                ctx.request_focus(focus);
            }
            ctx.capture_pointer(self.interaction_id);
            ctx.request_redraw();
            return Some(EventPropagation::Stop);
        }
        if event.is_pointer_event(PointerPhase::Move) && self.header_pressed.is_some() {
            if self.header_press_at(point).as_ref() != self.header_pressed.as_ref() {
                self.cancel_header_press(ctx);
            }
            return Some(EventPropagation::Stop);
        }
        if event.is_primary_pointer_event(PointerPhase::Up)
            && let Some(press) = self.header_pressed.take()
        {
            ctx.release_pointer(self.interaction_id);
            ctx.request_redraw();
            // 同时校验原视图给出的来源身份，不能把旧按压应用到新会话或同位置新按钮。
            if self.header_press_at(point).as_ref() == Some(&press) {
                self.execute_header_press(press);
            }
            return Some(EventPropagation::Stop);
        }
        // 平台Up后的合成Click只消费，不重复新建会话或切换面板；裸Click也不执行。
        (event.is_primary_pointer_event(PointerPhase::Click)
            && self.header_press_at(point).is_some())
        .then_some(EventPropagation::Stop)
    }

    fn execute_header_press(&mut self, press: HeaderPress) {
        match press.command {
            "dock/hide" => {
                self.set_panel_visible(&press.panel, false);
            }
            "dock/maximize" => {
                let maximized = press.maximized;
                self.set_maximized_panel(if maximized { None } else { Some(&press.panel) });
            }
            command => self.header_commands.push(DockHeaderCommand {
                command,
                source_token: press.source_token,
            }),
        }
    }
}
