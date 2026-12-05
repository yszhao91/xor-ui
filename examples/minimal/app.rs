//! 单窗口宿主：同一Runtime、事件适配、字体、GPU后端；不依赖Xor App。
use std::sync::Arc;
use winit::{
    event_loop::{ActiveEventLoop, EventLoopProxy},
    window::Window,
};
use xor_ui::{
    Button, ButtonConfig, Component, FrameStatus, Input, InputConfig, LayoutContainer, Padding,
    Transform2D, UIRenderContext, UiRuntime, WgpuBackend, WgpuInitError, WinitEventAdapter,
    WinitRuntimeHost,
};

#[cfg(target_arch = "wasm32")]
#[path = "async_frame.rs"]
mod async_frame;
#[path = "events.rs"]
mod events;
#[path = "observation.rs"]
mod observation;
use observation::report;

pub enum UserEvent {
    #[cfg(target_arch = "wasm32")]
    Ready(Box<Result<WgpuBackend, WgpuInitError>>),
    #[cfg(target_arch = "wasm32")]
    Wake,
    #[cfg(target_arch = "wasm32")]
    AsyncReady(Box<async_frame::Completed>),
}

pub struct App {
    window: Option<Arc<Window>>,
    backend: Option<WgpuBackend>,
    context: Option<UIRenderContext>,
    runtime: UiRuntime,
    adapter: WinitEventAdapter,
    host: WinitRuntimeHost,
    presented: bool,
    observed_input: String,
    observed_gallery: String,
    initial_size: (f64, f64),
    #[cfg(target_arch = "wasm32")]
    async_frame: async_frame::State,
    #[cfg(target_arch = "wasm32")]
    proxy: EventLoopProxy<UserEvent>,
}

impl App {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn new(proxy: EventLoopProxy<UserEvent>) -> Self {
        Self::new_sized(proxy, (640.0, 360.0))
    }

    pub fn new_sized(proxy: EventLoopProxy<UserEvent>, size: (f64, f64)) -> Self {
        let mut root = LayoutContainer::new(size.0 as f32, size.1 as f32)
            .with_padding(Padding::all(24.0))
            .with_spacing(16.0)
            .with_background(xor_ui::current_theme().colors.bg_base);
        root.add_child(Box::new(Button::new(
            ButtonConfig::new("Click / 点击").on_click(|| report("XOR_UI_BUTTON:clicked")),
        )));
        let mut input = Input::new(InputConfig::default().placeholder("输入 / Type here"));
        input.set_size((size.0 as f32 - 48.0).clamp(240.0, 400.0), 36.0);
        root.add_child(Box::new(input));
        Self::with_root(proxy, Box::new(root), size)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn new_gallery(
        proxy: EventLoopProxy<UserEvent>,
        category: crate::gallery::Category,
    ) -> Self {
        Self::new_gallery_sized(proxy, category, (1000.0, 760.0))
    }

    /// 尺寸单位为DIP；先按真实展示区装配，再交原Winit/GPU宿主，避免CSS缩小文字。
    pub fn new_gallery_sized(
        proxy: EventLoopProxy<UserEvent>,
        category: crate::gallery::Category,
        size: (f64, f64),
    ) -> Self {
        let mut root = crate::gallery::Gallery::new(category);
        root.resize(size.0 as f32, size.1 as f32);
        Self::with_root(proxy, Box::new(root), size)
    }

    fn with_root(
        proxy: EventLoopProxy<UserEvent>,
        root: Box<dyn Component>,
        initial_size: (f64, f64),
    ) -> Self {
        #[cfg(target_arch = "wasm32")]
        let host = {
            let mut host = WinitRuntimeHost::default();
            let wakeup = proxy.clone();
            host.set_clipboard_wakeup(move || {
                let _ = wakeup.send_event(UserEvent::Wake);
            });
            host
        };
        #[cfg(not(target_arch = "wasm32"))]
        let host = {
            let _ = proxy;
            WinitRuntimeHost::default()
        };
        Self {
            window: None,
            backend: None,
            context: None,
            runtime: UiRuntime::from_boxed(root),
            adapter: WinitEventAdapter::default(),
            host,
            presented: false,
            observed_input: String::new(),
            observed_gallery: String::new(),
            initial_size,
            #[cfg(target_arch = "wasm32")]
            async_frame: async_frame::State::new(),
            #[cfg(target_arch = "wasm32")]
            proxy,
        }
    }

    fn ready(&mut self, event_loop: &ActiveEventLoop, result: Result<WgpuBackend, WgpuInitError>) {
        let result = result
            .map_err(|error| error.to_string())
            .and_then(|backend| {
                backend
                    .create_render_context()
                    .map(|context| (backend, context))
                    .map_err(|error| error.to_string())
            });
        match result {
            Ok((backend, context)) => {
                self.backend = Some(backend);
                self.context = Some(context);
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            Err(error) => {
                report(&format!("初始化失败：{error}"));
                event_loop.exit();
            }
        }
    }

    fn draw(&mut self) {
        let (Some(backend), Some(context)) = (&mut self.backend, &mut self.context) else {
            return;
        };
        backend.sync_render_context_viewport(context);
        if let Some(root) = self
            .runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<LayoutContainer>()
        {
            root.size = (context.width as f32, context.height as f32);
        }
        if let Some(gallery) = self
            .runtime
            .root_mut()
            .as_any_mut()
            .downcast_mut::<crate::gallery::Gallery>()
        {
            gallery.resize(context.width as f32, context.height as f32);
        }
        let root = self.runtime.root_mut();
        root.layout();
        root.transform_mut()
            .update_world_transform(&Transform2D::identity());
        context.clear();
        self.runtime.render(context);
        #[cfg(target_arch = "wasm32")]
        if self.async_frame.should_start() {
            self.begin_async_frame();
            return;
        }
        match backend.render(context) {
            Ok(FrameStatus::Presented) => {
                if !self.presented {
                    self.presented = true;
                    observation::presented(self.runtime.root_mut(), context);
                }
                #[cfg(target_arch = "wasm32")]
                self.report_followup_frame();
                self.observe_gallery();
            }
            Err(error) => report(&format!("绘制失败：{error}")),
            _ => {}
        }
    }
}
