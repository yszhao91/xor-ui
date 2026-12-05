//! 原winit宿主事件桥接；默认基础示例的事件和日志语义保持不变。
use super::*;
use web_time::Instant;
use winit::{
    application::ApplicationHandler, dpi::LogicalSize, event::WindowEvent, window::WindowId,
};

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("xor-ui Rust / Web")
            .with_inner_size(LogicalSize::new(self.initial_size.0, self.initial_size.1));
        #[cfg(target_arch = "wasm32")]
        let attributes = {
            use winit::platform::web::WindowAttributesExtWebSys;
            attributes.with_append(true)
        };
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                report(&format!("窗口创建失败：{error}"));
                event_loop.exit();
                return;
            }
        };
        self.adapter.set_scale_factor(window.scale_factor());
        self.window = Some(Arc::clone(&window));
        #[cfg(not(target_arch = "wasm32"))]
        self.ready(event_loop, WgpuBackend::new(&window));
        #[cfg(target_arch = "wasm32")]
        {
            let proxy = self.proxy.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let result = WgpuBackend::new_async(&window).await;
                let _ = proxy.send_event(UserEvent::Ready(Box::new(result)));
            });
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        #[cfg(target_arch = "wasm32")]
        match event {
            UserEvent::Ready(result) => self.ready(event_loop, *result),
            UserEvent::AsyncReady(completed) => self.complete_async_frame(*completed),
            UserEvent::Wake => {
                if let Some(window) = &self.window {
                    self.host.synchronize(window, &mut self.runtime);
                    window.request_redraw();
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (event_loop, event);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(window) = &self.window else {
            return;
        };
        if window.id() != id {
            return;
        }
        if let Some(event) = self.adapter.translate(&event) {
            self.host.dispatch(window, &mut self.runtime, &event);
            self.observe_input();
            self.observe_gallery();
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(backend) = &mut self.backend {
                    backend.resize(size.width, size.height);
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                if let Some(backend) = &mut self.backend {
                    backend.set_scale_factor(scale_factor);
                }
            }
            WindowEvent::RedrawRequested => self.draw(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        // 最小例保持动画/光标更新；生产宿主可按Runtime脏状态调度帧。
        #[cfg(target_arch = "wasm32")]
        if self.async_frame.pending {
            return;
        }
        if let Some(window) = &self.window {
            self.host.tick(window, &mut self.runtime, Instant::now());
            window.request_redraw();
        }
    }
}
