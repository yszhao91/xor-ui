//! 工作台终端接线：原 Dock 决定位置，VT 控件负责输入，宿主负责进程。
use super::*;
use crate::PointerPhase;
pub(super) mod presentation;
pub(super) mod sessions;
mod text_menu;
impl EditorWorkbench {
    /// 每个通道第一次可见即启动；不抢焦点，也不循环重启用户已停止的会话。
    pub fn ensure_visible_terminal_started(&self) {
        if self.profile.terminal_enabled && self.terminal_rect().is_some() {
            self.with_state(|s| {
                let id = s.terminal.entries[s.terminal.active].0;
                if s.terminal.presented.insert(id) {
                    s.terminal.handle().request_start();
                }
            });
        }
    }
    /// 获取当前工作台的唯一终端屏幕/请求句柄；主窗与浮动窗共享同一会话。
    pub fn terminal_handle(&self) -> crate::TerminalHandle {
        self.read_state(|state| state.terminal.handle())
    }
    /// 所有独立终端通道，包含隐藏会话；宿主按稳定ID维护PTY。
    pub fn terminal_handles(&self) -> Vec<(u64, crate::TerminalHandle)> {
        self.read_state(|state| state.terminal.handles())
    }
    pub(super) fn terminal_rect(&self) -> Option<Rect> {
        self.dock_layout
            .get_active_panel_rects()
            .into_iter()
            .find_map(|(key, rect)| (key == "terminal").then(|| Self::dock_content_rect(rect)))
    }
    pub(super) fn open_terminal(&mut self, ctx: &mut xor_ui::core::EventCtx) {
        if !self.profile.terminal_enabled {
            return;
        }
        self.show_panel_raw("terminal");
        self.dock_layout.layout();
        if let Some(rect) = self.terminal_rect() {
            self.with_state(|state| {
                let count = state.terminal.entries.len();
                state.terminal.set_bounds(presentation::screen(rect, count));
                state
                    .terminal
                    .update_transform(&self.transform.world_transform);
                state.terminal.handle().request_start();
                ctx.request_focus(state.terminal.id());
            });
        }
        ctx.request_redraw();
    }
    pub(super) fn dispatch_terminal_event(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        event: &UiEvent,
    ) -> EventPropagation {
        let Some(rect) = self.terminal_rect() else {
            return EventPropagation::Continue;
        };
        if let UiEvent::Keyboard(key) = event
            && key.is_down()
            && key.ctrl
            && !key.shift
            && !key.alt
            && self.read_state(|s| ctx.has_focus(s.terminal.id()))
            && matches!(key.key, KeyCode::PageUp | KeyCode::PageDown)
        {
            self.apply_terminal_command(
                ctx,
                if key.key == KeyCode::PageDown {
                    "terminal/next"
                } else {
                    "terminal/previous"
                },
            );
            return EventPropagation::Stop;
        }
        let world = self.transform.world_transform;
        if let Some(local) = self.event_to_local(event)
            && let Some(point) = local.pointer_position()
            && local.is_primary_pointer_event(PointerPhase::Down)
        {
            let index = self.read_state(|s| {
                let count = s.terminal.entries.len();
                (count > 1)
                    .then(|| {
                        (0..count).find(|i| presentation::row(rect, *i, count).contains(point))
                    })
                    .flatten()
            });
            if let Some(index) = index {
                self.with_state(|s| s.terminal.active = index);
                self.open_terminal(ctx);
                return EventPropagation::Stop;
            }
        }
        self.with_state(|state| {
            let count = state.terminal.entries.len();
            state.terminal.set_bounds(presentation::screen(rect, count));
            state.terminal.update_transform(&world);
            Component::handle_event(&mut *state.terminal, ctx, event)
        })
    }
    pub(super) fn apply_terminal_command(
        &mut self,
        ctx: &mut xor_ui::core::EventCtx,
        key: &str,
    ) -> bool {
        let key = match key {
            "window/console"
            | "window/terminal"
            | "window/show/console"
            | "window/show/terminal"
                if self.profile.terminal_enabled =>
            {
                "terminal/open"
            }
            "window/toggle/console" if self.profile.terminal_enabled => "terminal/toggle",
            key => key,
        };
        match key {
            "terminal/new" if self.profile.terminal_enabled => {
                self.with_state(|s| s.terminal.create());
                self.open_terminal(ctx);
            }
            "terminal/close" if self.profile.terminal_enabled => {
                self.close_terminal(ctx, None);
            }
            "terminal/next" | "terminal/previous" if self.profile.terminal_enabled => {
                self.with_state(|s| s.terminal.cycle(key == "terminal/next"));
                self.open_terminal(ctx);
            }
            "terminal/toggle" if self.profile.terminal_enabled => {
                if self.terminal_rect().is_some()
                    && self.read_state(|state| ctx.has_focus(state.terminal.id()))
                {
                    if let Some(id) = self.dock_layout.panel_for_tab("terminal") {
                        if self.view_region("terminal")
                            == workspace::view_regions::ViewRegion::Panel
                        {
                            self.dock_layout.set_panel_visible(&id, false);
                        } else {
                            self.dock_layout.take_tab_by_key("terminal");
                        }
                        ctx.clear_focus();
                    }
                } else {
                    self.open_terminal(ctx);
                }
            }
            "terminal/open" if self.profile.terminal_enabled => self.open_terminal(ctx),
            "terminal/stop" if self.profile.terminal_enabled => {
                self.terminal_handle().request_stop()
            }
            _ => return false,
        }
        ctx.request_redraw();
        true
    }
    /// 普通命令关闭当前会话；标题意图必须仍指向原活动会话，校验与关闭共用原状态锁。
    pub(in crate::editor::workbench) fn close_terminal(
        &mut self,
        ctx: &mut crate::EventCtx,
        expected: Option<crate::ComponentId>,
    ) {
        let last = self.with_state(|s| {
            if expected.is_some_and(|id| id != s.terminal.id()) {
                return None;
            }
            let last = s.terminal.entries.len() == 1;
            s.terminal.close();
            Some(last)
        });
        match last {
            Some(true) => {
                self.dock_layout.take_tab_by_key("terminal");
                ctx.clear_focus();
            }
            Some(false) => self.open_terminal(ctx),
            None => return,
        }
        ctx.request_redraw();
    }
}
