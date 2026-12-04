//! 唯一原生事件循环验收宿主；失败统一记录并exit，不在回调中panic。
use super::native::Batch;
use std::time::{Duration, Instant};
use winit::{
    application::ApplicationHandler,
    dpi::{LogicalSize, PhysicalPosition},
    event::{
        ElementState, MouseButton, MouseScrollDelta, MouseWheelPointer, StartCause, WindowEvent,
    },
    event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy},
    window::{Window, WindowId},
};

#[derive(Debug)]
pub(super) enum Step {
    Send,
    Verify,
    Restore,
    Timeout,
}

#[derive(Debug)]
enum Seen {
    Button(ElementState),
    Wheel(MouseScrollDelta, Option<MouseWheelPointer>),
}

pub(super) struct Host {
    proxy: EventLoopProxy<Step>,
    windows: [Option<Window>; 2],
    batch: Option<Batch>,
    seen: Vec<Seen>,
    sending: bool,
    retiring: Option<WindowId>,
    closing: Vec<WindowId>,
    deadline: Instant,
    pub completed: usize,
    pub destroyed: usize,
    pub failure: Option<String>,
}

impl Host {
    pub fn new(proxy: EventLoopProxy<Step>) -> Self {
        Self {
            proxy,
            windows: [None, None],
            batch: None,
            seen: Vec::new(),
            sending: false,
            retiring: None,
            closing: Vec::new(),
            deadline: Instant::now() + Duration::from_secs(10),
            completed: 0,
            destroyed: 0,
            failure: None,
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: String) {
        if self.failure.is_none() {
            self.failure = Some(error);
        }
        event_loop.exit();
    }

    fn queue(&mut self, event_loop: &ActiveEventLoop, step: Step) {
        if let Err(error) = self.proxy.send_event(step) {
            self.fail(event_loop, format!("验收后续步骤无法唤醒：{error}"));
        }
    }

    fn create(event_loop: &ActiveEventLoop, index: usize) -> Result<Window, String> {
        event_loop
            .create_window(
                Window::default_attributes()
                    .with_title(format!("Xor native wheel order {index}"))
                    .with_visible(false)
                    .with_inner_size(LogicalSize::new(320.0, 240.0))
                    .with_position(PhysicalPosition::new(100 + index as i32 * 360, 100)),
            )
            .map_err(|e| e.to_string())
    }

    fn send(&mut self, event_loop: &ActiveEventLoop) -> Result<(), String> {
        let index = usize::from(self.completed == 1);
        let window = self.windows[index].as_ref().ok_or("验收窗口已经消失")?;
        let batch = Batch::prepare(window, self.completed == 1)?;
        self.seen.clear();
        self.batch = Some(batch);
        self.sending = true;
        self.batch.as_ref().ok_or("原批次不存在")?.send_reentrant();
        self.sending = false;
        self.queue(event_loop, Step::Verify);
        Ok(())
    }

    fn verify(&mut self, event_loop: &ActiveEventLoop) -> Result<(), String> {
        let batch = self.batch.as_ref().ok_or("未发送原输入")?;
        if self.seen.len() != 4 {
            return Err(format!(
                "阶段{}预期四条输入且各一次，实际{:?}",
                self.completed, self.seen
            ));
        }
        if !matches!(self.seen[0], Seen::Button(ElementState::Pressed))
            || !matches!(self.seen[2], Seen::Button(ElementState::Released))
        {
            return Err(format!("原Down→Wheel→Up→Wheel顺序被改变：{:?}", self.seen));
        }
        for (wheel_index, event_index) in [(0, 1), (1, 3)] {
            let Seen::Wheel(delta, Some(pointer)) = &self.seen[event_index] else {
                return Err(format!("滚轮缺少真实上下文或事件顺序错误：{:?}", self.seen));
            };
            let expected = if batch.horizontal {
                MouseScrollDelta::LineDelta(-1.0, 0.0)
            } else {
                MouseScrollDelta::LineDelta(0.0, 1.0)
            };
            if *delta != expected
                || pointer.position != batch.points[wheel_index]
                || (pointer.scale_factor - batch.scale).abs() > 1e-12
                || pointer.modifiers.control_key() != (wheel_index == 0)
                || pointer.modifiers.shift_key() != (wheel_index == 1)
            {
                return Err(format!(
                    "阶段{}包{}上下文错误：{:?}，位置{:?}，scale={}",
                    self.completed,
                    wheel_index,
                    self.seen[event_index],
                    batch.points[wheel_index],
                    batch.scale
                ));
            }
        }
        self.batch = None;
        self.completed += 1;
        if self.completed == 3 {
            self.closing = self.windows.iter().flatten().map(Window::id).collect();
            self.windows = [None, None];
            // winit的Window::drop实际PostMessage销毁；等待真实Destroyed后才退出。
        } else {
            if self.completed == 2 {
                self.retiring = self.windows[0].as_ref().map(Window::id);
                drop(self.windows[0].take());
                return Ok(());
            }
            self.queue(event_loop, Step::Send);
        }
        Ok(())
    }
}

impl ApplicationHandler<Step> for Host {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.windows.iter().any(Option::is_some) {
            return;
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.deadline));
        for index in 0..2 {
            match Self::create(event_loop, index) {
                Ok(window) => self.windows[index] = Some(window),
                Err(error) => {
                    self.fail(event_loop, error);
                    return;
                }
            }
        }
        self.queue(event_loop, Step::Send);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, step: Step) {
        if event_loop.exiting() {
            return;
        }
        let result = match step {
            Step::Send => self.send(event_loop),
            Step::Verify => self.verify(event_loop),
            Step::Restore => Self::create(event_loop, 2).map(|window| {
                self.windows[0] = Some(window);
                self.queue(event_loop, Step::Send);
            }),
            Step::Timeout => Err("真实Win32重入验收超过10秒".into()),
        };
        if let Err(error) = result {
            self.fail(event_loop, error);
        }
    }

    fn new_events(&mut self, event_loop: &ActiveEventLoop, _: StartCause) {
        if Instant::now() >= self.deadline && !event_loop.exiting() {
            self.fail(event_loop, "原事件循环已超过验收期限".into());
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if matches!(event, WindowEvent::Destroyed) {
            if self.retiring == Some(id) {
                self.retiring = None;
                self.destroyed += 1;
                self.queue(event_loop, Step::Restore);
            } else if self.closing.contains(&id) {
                self.closing.retain(|window| *window != id);
                self.destroyed += 1;
                if self.closing.is_empty() {
                    event_loop.exit();
                }
            }
            return;
        }
        let input = match event {
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => Seen::Button(state),
            WindowEvent::MouseWheel { delta, pointer, .. } => Seen::Wheel(delta, pointer),
            _ => return,
        };
        let Some(batch) = self.batch.as_ref() else {
            return;
        };
        if self.sending {
            self.fail(event_loop, "原winit回调重入借用，未缓冲Win32输入".into());
        } else if id != batch.window {
            self.fail(event_loop, "完整滚轮落入了其它原生窗口".into());
        } else {
            self.seen.push(input);
        }
    }
}
