//! component_contract：复用原类型和状态，保留原执行顺序。
use super::*;

impl ApplicationHandler for AppState {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window_attrs = Window::default_attributes()
                .with_title("Xor UI · Component Review")
                .with_inner_size(LogicalSize::new(1200, 800));

            let window = Arc::new(event_loop.create_window(window_attrs).unwrap());
            let renderer = match WgpuBackend::new(&window) {
                Ok(renderer) => renderer,
                Err(error) => {
                    eprintln!("failed to initialize Xor UI renderer: {error}");
                    event_loop.exit();
                    return;
                }
            };

            // 获取实际窗口尺寸
            let window_size = window.inner_size();
            let scale_factor = window.scale_factor() as f32;
            let window_width = window_size.width as f32 / scale_factor;
            let window_height = window_size.height as f32 / scale_factor;
            let root = self.build_root_container(window_width, window_height);

            self.window = Some(window.clone());
            self.renderer = Some(renderer);
            self.runtime = Some(UiRuntime::new(root));
            self.event_adapter.set_scale_factor(window.scale_factor());

            window.request_redraw();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if let Some(ui_event) = self.event_adapter.translate(&event) {
            let toggle_language = matches!(
                &ui_event,
                UiEvent::Keyboard(keyboard)
                    if keyboard.is_down()
                        && (keyboard.ctrl || keyboard.meta)
                        && keyboard.key == KeyCode::L
            );
            if toggle_language {
                self.toggle_language();
            } else {
                self.dispatch_ui_event(ui_event);
            }
        }

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                self.render();
            }
            WindowEvent::Resized(new_size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(new_size.width, new_size.height);
                    if let Some(context) = self.render_context.as_mut() {
                        renderer.sync_render_context_viewport(context);
                    }
                }
                if new_size.width > 0 && new_size.height > 0 {
                    let scale = self
                        .window
                        .as_ref()
                        .map_or(1.0, |window| window.scale_factor())
                        as f32;
                    let root = self.build_root_container(
                        new_size.width as f32 / scale,
                        new_size.height as f32 / scale,
                    );
                    self.runtime = Some(UiRuntime::new(root));
                    self.dirty = true;
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.set_scale_factor(scale_factor);
                    if let Some(context) = self.render_context.as_mut() {
                        renderer.sync_render_context_viewport(context);
                    }
                }
                self.rebuild_root_for_window();
                self.dirty = true;
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::ModifiersChanged(_) => {}
            WindowEvent::KeyboardInput { .. } | WindowEvent::Ime(_) => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::CursorMoved { .. } => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::MouseInput { .. } => {
                self.check_and_update_active_tab();
                self.dirty = true;
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::MouseWheel { .. } => {
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(runtime) = &mut self.runtime {
            self.dirty |= runtime.tick(Instant::now()).redraw_requested;
        }

        if self.dirty
            && let Some(window) = &self.window
        {
            window.request_redraw();
        }
    }
}
