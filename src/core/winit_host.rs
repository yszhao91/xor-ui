//! winit 宿主侧输入输出闭环。
//!
//! 所有窗口都通过本适配器应用光标、IME 候选窗和剪贴板命令，避免主窗口、
//! 浮动窗口与设置窗口各自遗漏一部分平台语义。

use std::collections::VecDeque;

#[cfg(not(target_arch = "wasm32"))]
use arboard::Clipboard;
#[cfg(target_arch = "wasm32")]
mod browser_clipboard;
#[cfg(target_arch = "wasm32")]
use browser_clipboard::Clipboard;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::window::{CursorIcon as WinitCursorIcon, Window};

use super::{ClipboardCommand, ClipboardEvent, CursorIcon, RuntimeOutcome, UiEvent, UiRuntime};

pub struct WinitRuntimeHost {
    clipboard: Option<Clipboard>,
    ime_allowed: bool,
    pointer_in_client: bool,
}

impl Default for WinitRuntimeHost {
    fn default() -> Self {
        Self {
            clipboard: Clipboard::new().ok(),
            ime_allowed: false,
            pointer_in_client: false,
        }
    }
}

impl WinitRuntimeHost {
    /// 在 about_to_wait 中推进原 Runtime，并仅按其结果请求同一窗口重绘。
    /// 没有第二套时钟或定时器；稳定界面不会从本入口持续获得绘制请求。
    /// 外部绘制挂起时宿主应延后调用，避免重入；非 winit 宿主直接消费 tick 输出。
    pub fn tick(
        &mut self,
        window: &Window,
        runtime: &mut UiRuntime,
        now: web_time::Instant,
    ) -> RuntimeOutcome {
        let outcome = runtime.tick(now);
        if outcome.redraw_requested {
            window.request_redraw();
        }
        outcome
    }

    /// 将宿主事务产生的延迟 UI 状态同步到运行时和原生窗口。
    pub fn synchronize(&mut self, window: &Window, runtime: &mut UiRuntime) -> RuntimeOutcome {
        let outcome = runtime.synchronize();
        self.finish(window, runtime, outcome)
    }

    /// 原生子表面聚焦也要消费失焦动作、剪贴板指令并更新输入法窗口。
    pub fn synchronize_native_focus(
        &mut self,
        window: &Window,
        runtime: &mut UiRuntime,
        target: super::ComponentId,
        active: bool,
    ) -> RuntimeOutcome {
        let outcome = runtime.synchronize_native_focus(target, active);
        self.finish(window, runtime, outcome)
    }

    /// 派发一个逻辑事件，并在返回前完成所有平台输出和剪贴板回送。
    pub fn dispatch(
        &mut self,
        window: &Window,
        runtime: &mut UiRuntime,
        event: &UiEvent,
    ) -> RuntimeOutcome {
        let size = window.inner_size();
        let scale = window.scale_factor().max(0.1) as f32;
        self.pointer_in_client = cursor_client_state(
            self.pointer_in_client,
            event,
            (size.width as f32 / scale, size.height as f32 / scale),
        );
        let outcome = runtime.dispatch_event(event);
        self.finish(window, runtime, outcome)
    }

    fn finish(
        &mut self,
        window: &Window,
        runtime: &mut UiRuntime,
        mut outcome: RuntimeOutcome,
    ) -> RuntimeOutcome {
        self.drain_platform_clipboard(runtime, &mut outcome);
        let mut clipboard = VecDeque::from(std::mem::take(&mut outcome.clipboard_commands));

        while let Some(command) = clipboard.pop_front() {
            match command {
                ClipboardCommand::Write(text) => {
                    if let Some(clipboard) = self.clipboard.as_mut()
                        && let Err(error) = clipboard.set_text(text)
                    {
                        log::warn!("写入系统剪贴板失败：{error}");
                    }
                }
                ClipboardCommand::Read => {
                    #[cfg(target_arch = "wasm32")]
                    if let Some(clipboard) = self.clipboard.as_mut() {
                        clipboard.read(runtime.focused());
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let text = self
                            .clipboard
                            .as_mut()
                            .and_then(|clipboard| clipboard.get_text().ok());
                        if let Some(text) = text {
                            let mut pasted = runtime
                                .dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste(text)));
                            clipboard.extend(std::mem::take(&mut pasted.clipboard_commands));
                            merge_outcomes(&mut outcome, pasted);
                        }
                    }
                }
            }
        }

        self.apply_window_state(window, &outcome);
        outcome
    }

    /// 浏览器异步剪贴板完成后唤醒原事件循环；宿主随后调用synchronize。
    #[cfg(target_arch = "wasm32")]
    pub fn set_clipboard_wakeup(&mut self, wakeup: impl Fn() + 'static) {
        if let Some(clipboard) = self.clipboard.as_mut() {
            clipboard.set_wakeup(wakeup);
        }
    }

    fn drain_platform_clipboard(&mut self, runtime: &mut UiRuntime, outcome: &mut RuntimeOutcome) {
        #[cfg(target_arch = "wasm32")]
        if let Some(clipboard) = self.clipboard.as_mut() {
            for (owner, text) in clipboard.take_completed() {
                // Promise返回时焦点可能已切换，不能把旧请求文本写到另一个编辑器。
                if owner.is_some() && owner == runtime.focused() {
                    merge_outcomes(
                        outcome,
                        runtime.dispatch_event(&UiEvent::Clipboard(ClipboardEvent::Paste(text))),
                    );
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (runtime, outcome);
    }

    fn apply_window_state(&mut self, window: &Window, outcome: &RuntimeOutcome) {
        // winit Windows的set_cursor会直接SetCursor；离开客户区后让OS装饰层拥有边角光标。
        // 主窗口、浮动面板和设置窗口共用此所有权，后台同步不能覆盖其它窗口/原生边框。
        if self.pointer_in_client || outcome.pointer_capture.is_some() {
            window.set_cursor(map_cursor(outcome.cursor));
        }

        let ime_allowed = outcome.ime_candidate_area.is_some();
        if self.ime_allowed != ime_allowed {
            window.set_ime_allowed(ime_allowed);
            self.ime_allowed = ime_allowed;
        }
        if let Some(area) = outcome.ime_candidate_area {
            let scale = window.scale_factor().max(0.1);
            window.set_ime_cursor_area(
                PhysicalPosition::new(
                    (f64::from(area.position.x) * scale).round() as i32,
                    (f64::from(area.position.y) * scale).round() as i32,
                ),
                PhysicalSize::new(
                    (f64::from(area.size.0) * scale).round().max(1.0) as u32,
                    (f64::from(area.size.1) * scale).round().max(1.0) as u32,
                ),
            );
        }
    }
}

fn cursor_client_state(previous: bool, event: &UiEvent, size: (f32, f32)) -> bool {
    if event.is_pointer_event(crate::PointerPhase::Leave)
        || matches!(event, UiEvent::Window(crate::WindowEvent::Unfocused))
    {
        return false;
    }
    event.pointer_position().map_or(previous, |point| {
        point.x >= 0.0 && point.y >= 0.0 && point.x < size.0 && point.y < size.1
    })
}

fn merge_outcomes(target: &mut RuntimeOutcome, source: RuntimeOutcome) {
    target.clipboard_commands.extend(source.clipboard_commands);
    target.consumed |= source.consumed;
    target.redraw_requested |= source.redraw_requested;
    target.cursor = source.cursor;
    target.ime_candidate_area = source.ime_candidate_area;
    target.focused = source.focused;
    target.pointer_capture = source.pointer_capture;
    for overlay in source.closed_overlays {
        if !target.closed_overlays.contains(&overlay) {
            target.closed_overlays.push(overlay);
        }
    }
    target
        .application_actions
        .extend(source.application_actions);
}

fn map_cursor(cursor: CursorIcon) -> WinitCursorIcon {
    match cursor {
        CursorIcon::Default => WinitCursorIcon::Default,
        CursorIcon::Pointer => WinitCursorIcon::Pointer,
        CursorIcon::Text => WinitCursorIcon::Text,
        CursorIcon::Crosshair => WinitCursorIcon::Crosshair,
        CursorIcon::Move => WinitCursorIcon::Move,
        CursorIcon::Grab => WinitCursorIcon::Grab,
        CursorIcon::Grabbing => WinitCursorIcon::Grabbing,
        CursorIcon::ResizeHorizontal => WinitCursorIcon::EwResize,
        CursorIcon::ResizeVertical => WinitCursorIcon::NsResize,
        CursorIcon::NotAllowed => WinitCursorIcon::NotAllowed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_cursor_client_ownership_leaves_os_border_and_other_windows_alone() {
        let size = (800.0, 600.0);
        assert!(cursor_client_state(
            false,
            &UiEvent::pointer_move(crate::Point::new(200.0, 150.0)),
            size
        ));
        assert!(!cursor_client_state(
            true,
            &UiEvent::pointer_move(crate::Point::new(-1.0, 150.0)),
            size
        ));
        assert!(!cursor_client_state(true, &UiEvent::pointer_leave(), size));
        assert!(!cursor_client_state(
            true,
            &UiEvent::Window(crate::WindowEvent::Unfocused),
            size
        ));
        assert!(!cursor_client_state(
            false,
            &UiEvent::Window(crate::WindowEvent::Resized {
                width: 900,
                height: 700
            }),
            size
        ));
        assert!(!cursor_client_state(
            false,
            &UiEvent::key_down(crate::KeyCode::Enter),
            size
        ));
        assert!(cursor_client_state(
            true,
            &UiEvent::key_down(crate::KeyCode::Enter),
            size
        ));
        assert_eq!(
            map_cursor(CursorIcon::ResizeVertical),
            WinitCursorIcon::NsResize
        );
    }
    #[test]
    fn cursor_mapping_covers_all_runtime_cursor_roles() {
        assert_eq!(map_cursor(CursorIcon::Text), WinitCursorIcon::Text);
        assert_eq!(map_cursor(CursorIcon::Grabbing), WinitCursorIcon::Grabbing);
        assert_eq!(
            map_cursor(CursorIcon::ResizeHorizontal),
            WinitCursorIcon::EwResize
        );
    }
}
