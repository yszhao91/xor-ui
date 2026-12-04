//! 编辑器 GPU UI 视觉诊断的模块装配。
use super::UIRenderContext;

mod ai_turn;
mod assets;
mod capture;
use super::visual_test_support::draw;
mod file_tabs;
mod fixture;
mod profile;
mod snapping;

mod atlas;

mod rounded_rect;
mod scissor;

mod cached_icons;
mod dock_header_actions;
mod input_selection;
mod native_icons;
mod source_control;
mod terminal;
mod vscode;

mod tool_groups;

mod domain_semantic_icons;
pub(crate) use draw::capture as capture_test_pixels;

mod cad_icon_producer;

mod terrain_brush_icons;

mod native_file_controls;
