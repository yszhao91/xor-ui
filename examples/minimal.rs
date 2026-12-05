//! 仅使用默认公开API的Rust/Web同源入口；具体宿主装配在支持叶中。
#[path = "minimal/app.rs"]
mod app;
#[path = "minimal/catalog.rs"]
mod catalog;
#[path = "minimal/gallery.rs"]
mod gallery;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 元数据命令在窗口/设备创建前运行，可在无显示服务器的CI和命令行直接检索。
    if std::env::args().nth(1).as_deref() == Some("--catalog") {
        println!("{}", serde_json::to_string_pretty(&catalog::catalog())?);
        return Ok(());
    }
    apply_theme(std::env::args().nth(2).as_deref().unwrap_or("light"))?;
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

/// 页面只读投影同一Rust目录；不在JavaScript再维护第二份控件能力清单。
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn component_catalog() -> String {
    catalog::catalog().to_string()
}

fn apply_theme(name: &str) -> Result<(), &'static str> {
    xor_ui::set_theme(match name {
        "light" => xor_ui::Theme::light(),
        "dark" => xor_ui::Theme::dark(),
        _ => return Err("主题必须为light或dark"),
    });
    Ok(())
}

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
    let size = if category.is_some() {
        (1000.0, 760.0)
    } else {
        (640.0, 360.0)
    };
    start_sized_app(font, category, "light", size)
}

/// 在线组件实验室入口；同一运行时、真实DIP尺寸与主题，原最小API保持默认行为。
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn start_showcase(
    font: Vec<u8>,
    category: &str,
    theme: &str,
    width: f64,
    height: f64,
) -> Result<(), wasm_bindgen::JsValue> {
    let category = if category == "basic" {
        None
    } else {
        Some(gallery::Category::parse(category).map_err(wasm_bindgen::JsValue::from_str)?)
    };
    if !width.is_finite()
        || !height.is_finite()
        || !(320.0..=2560.0).contains(&width)
        || !(240.0..=1600.0).contains(&height)
    {
        return Err(wasm_bindgen::JsValue::from_str(
            "展示区DIP尺寸须为320..2560×240..1600内的有限值",
        ));
    }
    start_sized_app(font, category, theme, (width, height))
}

#[cfg(target_arch = "wasm32")]
fn start_sized_app(
    font: Vec<u8>,
    category: Option<gallery::Category>,
    theme: &str,
    size: (f64, f64),
) -> Result<(), wasm_bindgen::JsValue> {
    use winit::platform::web::EventLoopExtWebSys;
    apply_theme(theme).map_err(wasm_bindgen::JsValue::from_str)?;
    xor_ui::FontSystem::install_shared_font_data([font])
        .map_err(|error| wasm_bindgen::JsValue::from_str(&error.to_string()))?;
    let event_loop = winit::event_loop::EventLoop::<app::UserEvent>::with_user_event()
        .build()
        .map_err(|error| wasm_bindgen::JsValue::from_str(&error.to_string()))?;
    let app = match category {
        Some(category) => app::App::new_gallery_sized(event_loop.create_proxy(), category, size),
        None => app::App::new_sized(event_loop.create_proxy(), size),
    };
    event_loop.spawn_app(app);
    Ok(())
}
