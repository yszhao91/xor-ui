//! 原生薄宿主；跨平台 Rust 异步接线仍在 lib，Web 宿主须自行调度它。
#[cfg(not(target_arch = "wasm32"))]
mod native;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    native::run()
}

// Web 编译使用 --lib；这个空入口不是浏览器页面或已呈现的证据。
#[cfg(target_arch = "wasm32")]
fn main() {}
