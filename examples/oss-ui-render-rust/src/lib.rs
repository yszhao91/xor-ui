//! 独立 Rust / WASM 消费者：UI 拥有共同帧，Renderer 只向原目标编码场景。
mod composition;
mod scene;

pub use composition::{draw_scene_and_ui, prepare_scene_renderer};
pub use scene::{demo_request, demo_scene};
