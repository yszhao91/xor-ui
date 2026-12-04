//! 独立消费者的单窗口宿主；复用原 UI 输入与呈现，不实现渲染算法。
use oss_ui_render_rust::{demo_request, demo_scene, draw_scene_and_ui, prepare_scene_renderer};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};
use xor_render::{canvas_wgpu::WgpuCanvasRenderer, production::ProductionRendererConfig};
use xor_ui::{
    Button, ButtonConfig, FrameStatus, LayoutContainer, Padding, Transform2D, UIRenderContext,
    UiRuntime, WgpuBackend, WinitEventAdapter, WinitRuntimeHost,
};

struct Ready {
    backend: WgpuBackend,
    ui: UIRenderContext,
    renderer: WgpuCanvasRenderer,
}

struct App {
    window: Option<Arc<Window>>,
    ready: Option<Ready>,
    runtime: UiRuntime,
    adapter: WinitEventAdapter,
    host: WinitRuntimeHost,
    hidden: bool,
    frame_limit: Option<u64>,
    presented: u64,
    deadline: Option<Instant>,
    next_hidden_frame: Option<Instant>,
    failure: Option<String>,
}

pub(super) fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut hidden = false;
    let mut frames = None;
    let mut args = std::env::args().skip(1);
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--hidden" => hidden = true,
            "--frames" => {
                let count: u64 = args.next().ok_or("--frames 缺少正整数")?.parse()?;
                if count == 0 {
                    return Err("--frames 必须大于零".into());
                }
                frames = Some(count);
            }
            _ => return Err(format!("未知参数：{argument}").into()),
        }
    }
    if hidden && frames.is_none() {
        return Err("隐藏窗口必须同时指定 --frames".into());
    }
    let mut root = LayoutContainer::new(960.0, 640.0).with_padding(Padding::all(24.0));
    // 根容器没有不透明背景，按钮叠在真实 Renderer 场景上。
    root.add_child(Box::new(Button::new(
        ButtonConfig::new("UI + Renderer / 点击验证")
            .on_click(|| println!("XOR_UI_RENDER_BUTTON:clicked")),
    )));
    let mut app = App {
        window: None,
        ready: None,
        runtime: UiRuntime::new(root),
        adapter: WinitEventAdapter::default(),
        host: WinitRuntimeHost::default(),
        hidden,
        frame_limit: frames,
        presented: 0,
        deadline: None,
        next_hidden_frame: None,
        failure: None,
    };
    EventLoop::new()?.run_app(&mut app)?;
    if let Some(error) = app.failure {
        return Err(error.into());
    }
    if frames.is_some_and(|limit| app.presented < limit) {
        return Err(format!("提前退出：实际 Presented {} 帧", app.presented).into());
    }
    Ok(())
}

impl App {
    fn fail(&mut self, event_loop: &ActiveEventLoop, error: impl std::fmt::Display) {
        let message = error.to_string();
        eprintln!("XOR_UI_RENDER_ERROR:{message}");
        self.failure = Some(message);
        event_loop.exit();
    }

    fn expired(&mut self, event_loop: &ActiveEventLoop) -> bool {
        if self
            .deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            self.fail(
                event_loop,
                format!(
                    "READY 后 30 秒内未完成限定帧数；实际 Presented {} 帧",
                    self.presented
                ),
            );
            return true;
        }
        false
    }

    /// 两种窗口模式复用一次绘制和计数；非 Presented 不能伪装成验收帧。
    fn draw_and_count(&mut self, event_loop: &ActiveEventLoop) {
        if event_loop.exiting() || self.expired(event_loop) {
            return;
        }
        match self.draw() {
            Ok(status) => {
                println!("XOR_UI_RENDER_FRAME:{status:?}");
                if status == FrameStatus::Presented {
                    self.presented += 1;
                } else if self.frame_limit.is_some() {
                    self.fail(event_loop, format!("限定帧验收未呈现：{status:?}"));
                    return;
                }
                if self.expired(event_loop) {
                    return;
                }
                if let Some(limit) = self.frame_limit {
                    if self.presented >= limit {
                        event_loop.exit();
                    } else if !self.hidden
                        && let Some(window) = &self.window
                    {
                        window.request_redraw();
                    }
                }
            }
            Err(error) => self.fail(event_loop, error),
        }
    }

    fn draw(&mut self) -> Result<FrameStatus, String> {
        let window = self.window.as_ref().ok_or("窗口尚未初始化")?;
        let ready = self.ready.as_mut().ok_or("GPU 尚未初始化")?;
        ready.backend.sync_render_context_viewport(&mut ready.ui);
        if let Some(root) = self
            .runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<LayoutContainer>()
        {
            root.size = (ready.ui.width as f32, ready.ui.height as f32);
        }
        self.runtime.root_mut().layout();
        self.runtime
            .root_mut()
            .transform_mut()
            .update_world_transform(&Transform2D::identity());
        ready.ui.clear();
        self.runtime.render(&mut ready.ui);
        let size = window.inner_size();
        let requests = [demo_request(size.width, size.height)];
        // 仅原生薄宿主在外层等待；库异步函数在 Web 由原事件循环 await。
        pollster::block_on(draw_scene_and_ui(
            &mut ready.backend,
            &mut ready.ui,
            &mut ready.renderer,
            &requests,
        ))
        .map_err(|error| error.to_string())
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let window = match event_loop.create_window(
            Window::default_attributes()
                .with_title("xor-ui + xor-render shared frame")
                .with_inner_size(LogicalSize::new(960.0, 640.0))
                .with_visible(!self.hidden),
        ) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                self.fail(event_loop, error);
                return;
            }
        };
        let prepared = pollster::block_on(async {
            let backend = WgpuBackend::new_async(&window)
                .await
                .map_err(|error| error.to_string())?;
            let ui = backend
                .create_render_context()
                .map_err(|error| error.to_string())?;
            let mut renderer =
                prepare_scene_renderer(&backend, ProductionRendererConfig::default())
                    .await
                    .map_err(|error| error.to_string())?;
            renderer.replace_scene(demo_scene());
            Ok::<_, String>(Ready {
                backend,
                ui,
                renderer,
            })
        });
        match prepared {
            Ok(ready) => {
                println!(
                    "XOR_UI_RENDER_READY:objects=2;lights=1;shared_context=true;format={:?};samples={}",
                    ready.backend.surface_format(),
                    ready.backend.sample_count()
                );
                self.adapter.set_scale_factor(window.scale_factor());
                self.ready = Some(ready);
                let now = Instant::now();
                self.deadline = self.frame_limit.map(|_| now + Duration::from_secs(30));
                self.next_hidden_frame = self.hidden.then_some(now);
                if !self.hidden {
                    window.request_redraw();
                }
                self.window = Some(window);
            }
            Err(error) => self.fail(event_loop, error),
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if event_loop.exiting() {
            return;
        }
        let Some(window) = &self.window else {
            return;
        };
        if window.id() != id {
            return;
        }
        if let Some(input) = self.adapter.translate(&event) {
            self.host.dispatch(window, &mut self.runtime, &input);
            window.request_redraw();
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(ready) = &mut self.ready {
                    ready.backend.resize(size.width, size.height);
                }
                window.request_redraw();
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                if let Some(ready) = &mut self.ready {
                    ready.backend.set_scale_factor(scale_factor);
                }
                window.request_redraw();
            }
            // 隐藏窗口只由下方有界节拍驱动，不能与 WM_PAINT 重复绘制/计数。
            WindowEvent::RedrawRequested if !self.hidden => self.draw_and_count(event_loop),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if event_loop.exiting() || self.ready.is_none() || self.expired(event_loop) {
            return;
        }
        if let Some(window) = &self.window {
            self.host.tick(window, &mut self.runtime, Instant::now());
        }
        // Windows 隐藏窗口不保证派发 WM_PAINT；仅有限验收绕过绘制事件调度。
        // WaitUntil 限制节拍，输入频繁唤醒也不会不断绘制。可见窗口仍事件驱动。
        if self
            .next_hidden_frame
            .is_some_and(|next| Instant::now() >= next)
        {
            self.draw_and_count(event_loop);
            self.next_hidden_frame = Some(Instant::now() + Duration::from_millis(16));
        }
        if !event_loop.exiting()
            && let Some(deadline) = self.deadline
        {
            let wake_at = self
                .next_hidden_frame
                .map_or(deadline, |next| next.min(deadline));
            event_loop.set_control_flow(ControlFlow::WaitUntil(wake_at));
        }
    }
}
