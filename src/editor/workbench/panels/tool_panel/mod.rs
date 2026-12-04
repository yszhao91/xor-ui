//! 通用工具面板的轻量装配，布局、正文、控件和滚动各有单一所有者。
mod controls;
mod items;
pub(in crate::editor::workbench) mod layout;
mod rendering;
pub(in crate::editor::workbench) mod scrollbar;
pub(in crate::editor::workbench) mod source_control;
pub(in crate::editor::workbench) use layout::{ToolPanelHit, ToolPanelLayout, layout_for_state};
pub(super) use rendering::render;
