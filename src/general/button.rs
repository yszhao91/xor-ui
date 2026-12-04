//! 按钮唯一公开入口；配置、取色、布局绘制与事件各有明确所有者。
mod builders;
mod colors;
mod component;
mod config;
mod config_builders;
mod content;
mod loading;
mod metrics;
mod model;
mod rendering;
mod types;
pub use colors::{get_button_bg_color, get_button_border_color, get_button_text_color};
pub use config::ButtonConfig;
pub use model::{Button, ButtonStyle};
pub use types::{ButtonShape, ButtonState, ButtonType, ButtonVariant};
#[cfg(test)]
#[path = "button/tests.rs"]
mod button_tests;
