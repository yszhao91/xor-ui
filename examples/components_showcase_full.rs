//! 组件展示主程序
//!
//! This is the canonical visual, interaction, and integration review surface
//! for the supported Xor UI component families.

mod showcase;

use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

use xor_ui::core::component::Component;
use xor_ui::core::theme::Size;
use xor_ui::core::{
    KeyCode, Language, Theme, UIRenderContext, UiEvent, UiRuntime, WgpuBackend, WinitEventAdapter,
    WinitRuntimeHost, current_language, set_language, set_theme, t,
};
use xor_ui::layout::{ScrollDirection, ScrollView, ScrollViewConfig};
use xor_ui::navigation::{Tab, TabType, Tabs, TabsConfig, TabsTheme};
use xor_ui::{AssetPickerRequest, INSPECTOR_ASSET_PICKER_ACTION, editor_theme};

const TAB_BAR_HEIGHT: f32 = 50.0;
const DEFAULT_TAB_KEY: &str = "editor";
const SHOWCASE_SHELL_PADDING: f32 = 20.0;

struct AppState {
    window: Option<Arc<Window>>,
    renderer: Option<WgpuBackend>,
    render_context: Option<UIRenderContext>,
    theme: Theme,

    // 根布局容器 = 窗口大小，包含所有 UI 组件
    // 结构：Container { Tabs, active_showcase.container }
    runtime: Option<UiRuntime>,

    // 当前激活的 tab
    active_tab: String,

    event_adapter: WinitEventAdapter,
    runtime_host: WinitRuntimeHost,

    // 脏标记 - 只有改变时才重绘
    dirty: bool,
}

impl AppState {
    fn new() -> Self {
        let active_tab = std::env::var("XOR_UI_SHOWCASE_TAB")
            .ok()
            .filter(|requested| {
                Self::main_tab_items()
                    .iter()
                    .any(|tab| tab.key == *requested)
            })
            .unwrap_or_else(|| DEFAULT_TAB_KEY.to_string());
        let theme = if active_tab == "editor" {
            editor_theme()
        } else {
            Theme::light()
        };
        set_theme(theme.clone());

        Self {
            window: None,
            renderer: None,
            render_context: None,
            theme,
            runtime: None, // 将在 resumed() 中初始化
            active_tab,
            event_adapter: WinitEventAdapter::default(),
            runtime_host: WinitRuntimeHost::default(),
            dirty: true,
        }
    }

    fn render(&mut self) {
        // 检查是否需要重绘（脏标记优化）
        if !self.dirty {
            return;
        }

        if let Some(renderer) = &mut self.renderer {
            // 初始化或复用 render_context
            if self.render_context.is_none() {
                match renderer.create_render_context() {
                    Ok(context) => self.render_context = Some(context),
                    Err(error) => {
                        eprintln!("failed to initialize font system: {error}");
                        return;
                    }
                }
            }

            if let Some(ctx) = self.render_context.as_mut() {
                // Clear every renderer through the single frame API.
                ctx.clear();

                // 清空背景
                ctx.fill_rounded_rect(
                    xor_ui::core::Rect::new(0.0, 0.0, ctx.width as f32, ctx.height as f32),
                    ctx.width as f32,
                    ctx.height as f32,
                    0.0,
                    self.theme.colors.bg_base,
                );

                // 使用根容器渲染整个应用
                // 根容器 = 窗口大小，包含所有子组件
                if let Some(runtime) = &mut self.runtime {
                    use xor_ui::core::transform::Transform2D;

                    // 根容器从 (0, 0) 开始，填满整个窗口
                    let root = runtime.root_mut();
                    root.transform_mut().set_position(0.0, 0.0);
                    root.transform_mut()
                        .update_world_transform(&Transform2D::identity());

                    // 渲染根容器（会递归渲染所有子组件）
                    runtime.render(ctx);
                }

                // 提交渲染到 GPU
                if let Err(error) = renderer.render(ctx) {
                    eprintln!("render failed: {error}");
                }
            }
        }

        // 渲染完成，重置脏标记
        self.dirty = false;
    }

    fn dispatch_ui_event(&mut self, event: UiEvent) {
        let outcome = match (self.window.as_ref(), self.runtime.as_mut()) {
            (Some(window), Some(runtime)) => {
                Some(self.runtime_host.dispatch(window.as_ref(), runtime, &event))
            }
            // 无窗口验收仍复用同一运行时，原生窗口的输入桥继续归原宿主处理。
            (None, Some(runtime)) => Some(runtime.dispatch_event(&event)),
            _ => None,
        };
        if let Some(outcome) = outcome {
            self.dirty |= outcome.redraw_requested;
            for action in outcome.application_actions {
                if action.name != INSPECTOR_ASSET_PICKER_ACTION {
                    continue;
                }
                let Some(payload) = action.payload else {
                    continue;
                };
                let request = match serde_json::from_str::<AssetPickerRequest>(&payload) {
                    Ok(request) => request,
                    Err(error) => {
                        eprintln!("invalid Inspector asset-picker request: {error}");
                        continue;
                    }
                };
                if let Some(runtime) = &mut self.runtime {
                    self.dirty |= Self::apply_asset_picker_request(runtime.root_mut(), &request);
                }
            }
        }
    }

    fn apply_asset_picker_request(
        component: &mut dyn Component,
        request: &AssetPickerRequest,
    ) -> bool {
        if let Some(workbench) = component
            .as_any_mut()
            .downcast_mut::<showcase::EditorWorkbench>()
        {
            return workbench.open_asset_picker_request(request);
        }
        let mut handled = false;
        component.visit_children_mut(&mut |child| {
            if !handled {
                handled = Self::apply_asset_picker_request(child, request);
            }
        });
        handled
    }

    fn toggle_language(&mut self) {
        let next = match current_language() {
            Language::ZhCn => Language::En,
            Language::En => Language::ZhCn,
        };
        set_language(next);

        if let Some(size) = self.window.as_ref().map(|window| window.inner_size()) {
            let scale = self
                .window
                .as_ref()
                .map_or(1.0, |window| window.scale_factor()) as f32;
            let root =
                self.build_root_container(size.width as f32 / scale, size.height as f32 / scale);
            self.runtime = Some(UiRuntime::new(root));
        }
        self.dirty = true;
    }

    fn check_and_update_active_tab(&mut self) {
        use xor_ui::ComponentContainer;

        let next_active_tab = self
            .runtime
            .as_mut()
            .and_then(|runtime| {
                runtime
                    .root_mut()
                    .as_any_mut()
                    .downcast_mut::<xor_ui::LayoutContainer>()
            })
            .and_then(|root| root.children_mut().first_mut())
            .and_then(|component| component.as_any_mut().downcast_mut::<Tabs>())
            .map(|tabs| tabs.config.active_key.clone());

        if let Some(next_active_tab) = next_active_tab
            && next_active_tab != self.active_tab
        {
            self.active_tab = next_active_tab;
            self.theme = if self.active_tab == "editor" {
                editor_theme()
            } else {
                Theme::light()
            };
            set_theme(self.theme.clone());
            self.render_context = None;
            self.rebuild_root_for_window();
        }
    }
}

#[cfg(test)]
#[path = "components_showcase_full/tests.rs"]
mod tests;

fn main() {
    env_logger::init();

    if std::env::var("XOR_UI_DEBUG_LAYOUT").as_deref() == Ok("1") {
        xor_ui::core::enable_debug_mode();
    }

    let event_loop = EventLoop::new().unwrap();
    let mut app = AppState::new();
    event_loop.run_app(&mut app).unwrap();
}

#[path = "components_showcase_full/catalog.rs"]
mod catalog;
#[path = "components_showcase_full/layout.rs"]
mod layout;

#[path = "components_showcase_full/component_contract.rs"]
mod component_contract;
