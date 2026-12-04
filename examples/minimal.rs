//! 仅使用默认公开API的Rust/Web同源入口；具体宿主装配在支持叶中。
#[path = "minimal/app.rs"]
mod app;
#[path = "minimal/gallery.rs"]
mod gallery;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = winit::event_loop::EventLoop::<app::UserEvent>::with_user_event().build()?;
    let mut app = match std::env::args().nth(1) {
        Some(category) => app::App::new_gallery(
            event_loop.create_proxy(),
            gallery::Category::parse(&category)?,
        ),
        None => app::App::new(event_loop.create_proxy()),
    };
    event_loop.run_app(&mut app)?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn main() {}

/// 页面提供有授权的TTF/OTF字节；字体必须先于控件和渲染上下文安装。
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn start(font: Vec<u8>) -> Result<(), wasm_bindgen::JsValue> {
    start_app(font, None)
}

/// 与基础示例共用宿主；每页只启动一次，category严格选取公开组件演示组。
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn start_gallery(font: Vec<u8>, category: &str) -> Result<(), wasm_bindgen::JsValue> {
    let category = gallery::Category::parse(category).map_err(wasm_bindgen::JsValue::from_str)?;
    start_app(font, Some(category))
}

#[cfg(target_arch = "wasm32")]
fn start_app(
    font: Vec<u8>,
    category: Option<gallery::Category>,
) -> Result<(), wasm_bindgen::JsValue> {
    use winit::platform::web::EventLoopExtWebSys;
    xor_ui::FontSystem::install_shared_font_data([font])
        .map_err(|error| wasm_bindgen::JsValue::from_str(&error.to_string()))?;
    let event_loop = winit::event_loop::EventLoop::<app::UserEvent>::with_user_event()
        .build()
        .map_err(|error| wasm_bindgen::JsValue::from_str(&error.to_string()))?;
    let app = match category {
        Some(category) => app::App::new_gallery(event_loop.create_proxy(), category),
        None => app::App::new(event_loop.create_proxy()),
    };
    event_loop.spawn_app(app);
    Ok(())
}
