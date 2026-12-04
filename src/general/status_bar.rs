//! 共用状态栏：单一模型、真实字体度量、有界呈现与指针交互。
mod config;
mod geometry;
mod input;
mod item;
mod model;
mod rendering;

pub use config::StatusBarConfig;
pub use item::{StatusBarItem, StatusBarItemPlacement, StatusBarItemTone};
pub use model::StatusBar;

#[cfg(test)]
mod geometry_tests;
#[cfg(test)]
mod tests;
