//! 工作台行为合同的轻量聚合入口。

use super::*;

mod application_close;

mod collection_scroll;
mod console;
mod default_layout;
mod docking;
pub(super) mod fixture;
mod hierarchy;
mod hierarchy_search;
mod inspector;
mod inspector_popup;
mod layout;
mod menu_hover;
mod menu_select;
mod object_creation;
mod output_log_selection;
mod presentation;
mod resize_cursor;
mod resource_controls;
mod resource_readability;
mod row_scroll;
mod runtime_focus;
mod scene_tools;
mod shared_view_lifecycle;
mod single_tab_input_lifecycle;
mod state_actions;
mod text_selection;
mod tool_inspector;
mod tool_scroll;
mod toolbar_hover;
mod workspace_presentation;
